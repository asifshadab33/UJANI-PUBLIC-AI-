//! Encrypted, bounded metadata-only cache for repeated local file searches.
//! Cache entries are hints: callers must compare the current full directory inventory
//! and re-open every returned file before displaying a cached result.
use aes_gcm::{aead::{Aead, KeyInit, Payload}, Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager};
use zeroize::Zeroizing;

const KEYRING_SERVICE: &str = "org.ujani.publicai";
const KEYRING_USER: &str = "local-search-cache-v1";
const CIPHER_PREFIX: &str = "ujani-search:v1:";
const MAX_CACHE_ENTRIES: i64 = 50;
const MAX_CACHE_BYTES: i64 = 10 * 1024 * 1024;
const MAX_CACHE_ROW_BYTES: usize = 4 * 1024 * 1024;
const NEGATIVE_TTL_SECONDS: i64 = 24 * 60 * 60;
const CACHE_PROVIDER_VERSION: &str = "bounded-local-search-v1";
const CACHE_PARSER_VERSION: u32 = 3;
const ALLOWED_RETENTION_DAYS: [i64; 4] = [0, 7, 30, 90];

#[derive(Debug, Clone, Serialize)]
pub struct CacheSettings {
    pub enabled: bool,
    /// 0 means retain until the user clears the cache; storage remains bounded.
    pub retention_days: i64,
    pub max_entries: i64,
    pub max_bytes: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct RecentSearch {
    pub query: String,
    pub created_at: i64,
}

/// Reads wall-clock Unix time and rejects clocks earlier than the epoch.
fn now_seconds() -> Result<i64, String> {
    SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs().min(i64::MAX as u64) as i64)
        .map_err(|error| format!("System clock is before the Unix epoch: {error}"))
}

/// Opens the app-local cache with restrictive directory permissions.
fn open(app: &AppHandle) -> Result<Connection, String> {
    let mut dir: PathBuf = app.path().app_data_dir()
        .map_err(|error| format!("Could not locate UJANI app data directory: {error}"))?;
    fs::create_dir_all(&dir).map_err(|error| format!("Could not create UJANI app data directory: {error}"))?;
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700)).map_err(|error| error.to_string())?;
    }
    dir.push("local-search-cache.sqlite3");
    open_database(&dir)
}

/// Opens or safely rebuilds the disposable cache database without destroying newer schemas.
fn open_database(path: &Path) -> Result<Connection, String> {
    let db = Connection::open(path).map_err(|error| format!("Could not open local search cache: {error}"))?;
    db.busy_timeout(std::time::Duration::from_secs(3)).map_err(|error| error.to_string())?;
    if let Err(error) = initialize(&db) {
        // Never destroy a cache written by a newer application schema. Recover only
        // from explicit corruption signals; other failures remain cache misses.
        if error.contains("newer than this UJANI build") {
            return Err(error);
        }
        let corrupt = error.contains("integrity check failed")
            || error.contains("malformed")
            || error.contains("not a database");
        if !corrupt { return Err(error); }
        drop(db);
        fs::remove_file(path).map_err(|remove_error| format!("Could not recover the local search cache after corruption ({error}): {remove_error}"))?;
        let recovered = Connection::open(path).map_err(|open_error| open_error.to_string())?;
        recovered.busy_timeout(std::time::Duration::from_secs(3)).map_err(|busy_error| busy_error.to_string())?;
        initialize(&recovered)?;
        #[cfg(unix)] {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|permission_error| permission_error.to_string())?;
        }
        return Ok(recovered);
    }
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(|error| error.to_string())?;
    }
    Ok(db)
}

/// Creates the versioned cache schema and verifies SQLite integrity.
fn initialize(db: &Connection) -> Result<(), String> {
    // These are connection-local settings and do not mutate the on-disk schema.
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;")
        .map_err(|error| format!("Could not configure local search cache: {error}"))?;

    // Acquire the write lock before checking the version. A newer database is
    // rejected before any schema, settings or data changes can be made.
    db.execute_batch("BEGIN IMMEDIATE;")
        .map_err(|error| format!("Could not start local search cache migration: {error}"))?;
    let migration = (|| -> Result<(), String> {
        let current_schema: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))
            .map_err(|error| format!("Could not read search-cache schema version: {error}"))?;
        if current_schema > 2 {
            return Err("Local search cache schema is newer than this UJANI build.".into());
        }

        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS cache_settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
             INSERT OR IGNORE INTO cache_settings(key,value) VALUES('enabled','false');
             INSERT OR IGNORE INTO cache_settings(key,value) VALUES('retention_days','30');
             CREATE TABLE IF NOT EXISTS approved_scopes(
               scope_id TEXT PRIMARY KEY,
               encrypted_path TEXT NOT NULL,
               created_at INTEGER NOT NULL
             );
             CREATE TABLE IF NOT EXISTS search_cache(
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               scope_id TEXT NOT NULL,
               request_key TEXT NOT NULL,
               inventory_ciphertext TEXT NOT NULL,
               payload_ciphertext TEXT NOT NULL,
               is_negative INTEGER NOT NULL CHECK(is_negative IN (0,1)),
               created_at INTEGER NOT NULL,
               last_access INTEGER NOT NULL,
               UNIQUE(scope_id,request_key),
               FOREIGN KEY(scope_id) REFERENCES approved_scopes(scope_id) ON DELETE CASCADE
             );
             CREATE INDEX IF NOT EXISTS idx_search_cache_lru ON search_cache(last_access ASC);
             CREATE INDEX IF NOT EXISTS idx_search_cache_scope ON search_cache(scope_id);
             CREATE TABLE IF NOT EXISTS recent_searches(
               id INTEGER PRIMARY KEY AUTOINCREMENT,
               scope_id TEXT NOT NULL,
               request_key TEXT NOT NULL,
               encrypted_query TEXT NOT NULL,
               is_negative INTEGER NOT NULL CHECK(is_negative IN (0,1)),
               created_at INTEGER NOT NULL,
               last_access INTEGER NOT NULL,
               UNIQUE(scope_id,request_key),
               FOREIGN KEY(scope_id) REFERENCES approved_scopes(scope_id) ON DELETE CASCADE
             );
             CREATE INDEX IF NOT EXISTS idx_recent_searches_lru ON recent_searches(created_at DESC);"
        ).map_err(|error| format!("Could not initialise local search cache: {error}"))?;

        // Version-1 installs implicitly enabled caching. Do not infer consent:
        // clear those legacy cache entries, recent phrases and approved scopes.
        if current_schema < 2 {
            db.execute_batch(
                "UPDATE cache_settings SET value='false' WHERE key='enabled';
                 DELETE FROM search_cache;
                 DELETE FROM recent_searches;
                 DELETE FROM approved_scopes;
                 PRAGMA user_version=2;"
            ).map_err(|error| format!("Could not migrate local search cache to schema v2: {error}"))?;
        }
        db.execute_batch("COMMIT;")
            .map_err(|error| format!("Could not commit local search cache migration: {error}"))
    })();
    if let Err(error) = migration {
        let _ = db.execute_batch("ROLLBACK;");
        return Err(error);
    }
    let check: String = db.query_row("PRAGMA quick_check", [], |row| row.get(0))
        .map_err(|error| format!("Could not verify local search cache: {error}"))?;
    if check != "ok" {
        return Err("Local search cache integrity check failed.".into());
    }
    Ok(())
}

/// Reads and normalizes persisted cache preferences.
fn settings_from_db(db: &Connection) -> Result<CacheSettings, String> {
    let enabled: String = db.query_row("SELECT value FROM cache_settings WHERE key='enabled'", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let retention: String = db.query_row("SELECT value FROM cache_settings WHERE key='retention_days'", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    let retention_days = retention.parse::<i64>().unwrap_or(30);
    Ok(CacheSettings {
        enabled: enabled == "true",
        retention_days: if ALLOWED_RETENTION_DAYS.contains(&retention_days) { retention_days } else { 30 },
        max_entries: MAX_CACHE_ENTRIES,
        max_bytes: MAX_CACHE_BYTES,
    })
}

/// Open flags keep cache reads read-only and reject a final-component symlink atomically at SQLite open.
fn read_only_cache_open_flags() -> OpenFlags {
    OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW
}

/// Open an existing cache file read-only. Missing cache storage is a normal empty state.
fn open_existing_cache_read_only(path: &Path) -> Result<Option<Connection>, String> {
    match fs::symlink_metadata(path) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not inspect local search-cache settings: {error}")),
        Ok(metadata) if metadata.file_type().is_symlink() => {
            return Err("Local search-cache database must not be a symbolic link.".into());
        }
        Ok(metadata) if !metadata.file_type().is_file() => {
            return Err("Local search-cache settings are not stored in a regular file.".into());
        }
        Ok(_) => {}
    }
    // macOS exposes the temporary directory through /var, which is a symlink
    // to /private/var. Resolve the OS-managed parent directory first, then keep
    // SQLite NOFOLLOW on the final database component to reject a database symlink.
    // The app-data parent is OS-managed; this is not a claim that arbitrary parent
    // directory trees supplied by an untrusted caller are safe.
    let file_name = path.file_name()
        .ok_or_else(|| "Local search-cache path has no file name.".to_string())?;
    let parent = path.parent()
        .ok_or_else(|| "Local search-cache path has no parent directory.".to_string())?;
    let canonical_parent = parent.canonicalize()
        .map_err(|error| format!("Could not resolve local search-cache directory: {error}"))?;
    let canonical_path = canonical_parent.join(file_name);
    let db = Connection::open_with_flags(&canonical_path, read_only_cache_open_flags())
        .map_err(|error| format!("Could not open local search cache read-only: {error}"))?;
    db.busy_timeout(Duration::from_secs(3)).map_err(|error| error.to_string())?;
    Ok(Some(db))
}

fn default_cache_settings() -> CacheSettings {
    CacheSettings {
        enabled: false,
        retention_days: 30,
        max_entries: MAX_CACHE_ENTRIES,
        max_bytes: MAX_CACHE_BYTES,
    }
}

/// Avoid treating legacy version-1 cache enablement as user consent.
fn read_only_settings_from_db(db: &Connection) -> Result<CacheSettings, String> {
    let schema_version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| format!("Could not read search-cache schema version: {error}"))?;
    if schema_version < 2 {
        return Ok(default_cache_settings());
    }
    if schema_version > 2 {
        return Err("Local search cache schema is newer than this UJANI build.".into());
    }
    settings_from_db(db)
}

/// Read settings without creating, migrating, repairing, trimming or writing cache storage.
fn cache_settings_from_path(path: &Path) -> Result<Option<CacheSettings>, String> {
    let Some(db) = open_existing_cache_read_only(path)? else { return Ok(None); };
    read_only_settings_from_db(&db).map(Some)
}

fn cache_settings_read_only(app: &AppHandle) -> Result<CacheSettings, String> {
    let mut path: PathBuf = app.path().app_data_dir()
        .map_err(|error| format!("Could not locate UJANI app data directory: {error}"))?;
    path.push("local-search-cache.sqlite3");
    Ok(cache_settings_from_path(&path)?.unwrap_or_else(default_cache_settings))
}

/// Read the current opt-in state without creating, migrating, repairing or writing the cache DB.
fn cache_enabled_from_path(path: &Path) -> Result<bool, String> {
    Ok(cache_settings_from_path(path)?.map(|settings| settings.enabled).unwrap_or(false))
}

fn cache_enabled_without_mutation(app: &AppHandle) -> Result<bool, String> {
    let mut path: PathBuf = app
        .path()
        .app_data_dir()
        .map_err(|error| format!("Could not locate UJANI app data directory: {error}"))?;
    path.push("local-search-cache.sqlite3");
    cache_enabled_from_path(&path)
}

fn cache_enable_confirmation_required(currently_enabled: bool, requested_enabled: bool) -> bool {
    requested_enabled && !currently_enabled
}

fn cache_enable_confirmation_message(retention_days: i64) -> String {
    let retention = match retention_days {
        0 => "until cleared (still limited to 50 entries / 10 MiB)",
        7 => "7 days",
        30 => "30 days",
        90 => "90 days",
        _ => "the selected retention period",
    };
    format!(
        "UJANI is asking to enable the encrypted local search cache. It remembers validated search-result metadata and recent search phrases for folders you explicitly select. Folder paths and search phrases are encrypted with AES-256-GCM using a key held in the operating-system credential vault. Document contents and match excerpts are not cached. Retention: {retention}. No-result searches expire after 24 hours regardless of the retention choice. Storage is limited to 50 entries / 10 MiB. If the credential vault is unavailable, UJANI skips caching and performs a fresh search. This data stays on this device and is not sent to a cloud service. You can turn caching off at any time; doing so clears the cache. Enable?"
    )
}

fn decode_cache_key(encoded: String) -> Result<Zeroizing<[u8; 32]>, String> {
    let encoded = Zeroizing::new(encoded);
    let mut decoded = Zeroizing::new(vec![0_u8; encoded.len()]);
    let length = B64.decode_slice(encoded.as_bytes(), &mut decoded[..])
        .map_err(|_| "Stored search-cache key is invalid.".to_string())?;
    decoded.truncate(length);
    let key: [u8; 32] = decoded.as_slice().try_into()
        .map_err(|_| "Stored search-cache key has an invalid length.".to_string())?;
    Ok(Zeroizing::new(key))
}

/// Reads the existing cache key without creating one; read-only commands must not mutate the vault.
fn cache_key_existing() -> Result<Zeroizing<[u8; 32]>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("OS credential vault unavailable: {error}"))?;
    match entry.get_password() {
        Ok(encoded) => decode_cache_key(encoded),
        Err(keyring::Error::NoEntry) => Err("Local search-cache key is missing; recent searches cannot be decrypted.".into()),
        Err(error) => Err(format!("Could not read search-cache key from the OS credential vault: {error}")),
    }
}

/// Loads or creates the cache encryption key in the operating-system credential vault.
fn cache_key() -> Result<Zeroizing<[u8; 32]>, String> {
    let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
        .map_err(|error| format!("OS credential vault unavailable: {error}"))?;
    match entry.get_password() {
        Ok(encoded) => decode_cache_key(encoded),
        Err(keyring::Error::NoEntry) => {
            let key = Zeroizing::new(crate::os_random_bytes::<32>()?);
            let encoded = Zeroizing::new(B64.encode(*key));
            entry.set_password(encoded.as_str())
                .map_err(|error| format!("Could not protect search-cache key in the OS credential vault: {error}"))?;
            Ok(key)
        }
        Err(error) => Err(format!("Could not read search-cache key from the OS credential vault: {error}")),
    }
}

/// Encrypts one cache field with AES-GCM and context-bound associated data.
fn encrypt(key: &[u8; 32], value: &[u8], aad: &[u8]) -> Result<String, String> {
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| "Invalid search-cache key.".to_string())?;
    let nonce_bytes = crate::os_random_bytes::<12>()?;
    let nonce = Nonce::from_slice(&nonce_bytes);
    let ciphertext = cipher.encrypt(nonce, Payload { msg: value, aad })
        .map_err(|_| "Could not encrypt local search-cache data.".to_string())?;
    let mut payload = nonce_bytes.to_vec();
    payload.extend_from_slice(&ciphertext);
    Ok(format!("{CIPHER_PREFIX}{}", B64.encode(payload)))
}

/// Authenticates and decrypts one cache field, rejecting modified or mis-scoped ciphertext.
fn decrypt(key: &[u8; 32], value: &str, aad: &[u8]) -> Result<Vec<u8>, String> {
    let encoded = value.strip_prefix(CIPHER_PREFIX)
        .ok_or_else(|| "Search-cache entry has an unsupported encryption version.".to_string())?;
    let payload = B64.decode(encoded).map_err(|_| "Search-cache ciphertext is malformed.".to_string())?;
    if payload.len() < 28 { return Err("Search-cache ciphertext is incomplete.".into()); }
    let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| "Invalid search-cache key.".to_string())?;
    let (nonce, ciphertext) = payload.split_at(12);
    cipher.decrypt(Nonce::from_slice(nonce), Payload { msg: ciphertext, aad })
        .map_err(|_| "Search-cache authentication failed.".into())
}

/// Builds authenticated context for an encrypted approved-scope path.
fn scope_aad(scope_id: &str) -> Vec<u8> {
    format!("ujani|local-search-scope|v1|{scope_id}").into_bytes()
}

/// Builds authenticated context for a particular encrypted cache field.
fn entry_aad(scope_id: &str, request_key: &str, kind: &str) -> Vec<u8> {
    format!("ujani|local-search-entry|v1|{scope_id}|{request_key}|{kind}").into_bytes()
}

/// Resolves a user-selected canonical folder to a native-generated opaque scope ID.
fn scope_for_path(db: &mut Connection, key: &[u8; 32], root: &Path, create: bool) -> Result<Option<String>, String> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|error| error.to_string())?;
    let scope_id = scope_for_path_in_transaction(&tx, key, root, create)?;
    tx.commit().map_err(|error| error.to_string())?;
    Ok(scope_id)
}

/// Scope lookup/creation inside the caller's transaction so cache consent and
/// scope registration can be serialized with a concurrent disable-and-clear.
fn scope_for_path_in_transaction(
    tx: &Transaction<'_>,
    key: &[u8; 32],
    root: &Path,
    create: bool,
) -> Result<Option<String>, String> {
    let canonical = fs::canonicalize(root).map_err(|error| format!("Could not resolve selected folder: {error}"))?;
    let canonical_text = canonical.to_str().ok_or_else(|| "This folder path cannot be safely represented for encrypted caching; search will run without cache.".to_string())?;
    let mut statement = tx.prepare("SELECT scope_id,encrypted_path FROM approved_scopes")
        .map_err(|error| error.to_string())?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .map_err(|error| error.to_string())?;
    let mut found = None;
    for row in rows {
        let (scope_id, encrypted_path) = row.map_err(|error| error.to_string())?;
        if decrypt(key, &encrypted_path, &scope_aad(&scope_id)).ok()
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .as_deref() == Some(canonical_text) {
            found = Some(scope_id);
            break;
        }
    }
    drop(statement);
    if let Some(scope_id) = found {
        return Ok(Some(scope_id));
    }
    if !create {
        return Ok(None);
    }
    let random = crate::os_random_bytes::<16>()?;
    let scope_id = random.iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    let encrypted_path = encrypt(key, canonical_text.as_bytes(), &scope_aad(&scope_id))?;
    tx.execute(
        "INSERT INTO approved_scopes(scope_id,encrypted_path,created_at) VALUES(?1,?2,?3)",
        params![scope_id, encrypted_path, now_seconds()?],
    ).map_err(|error| error.to_string())?;
    Ok(Some(scope_id))
}

/// Hashes normalized search inputs and the provider/parser versions into a non-reversible key.
fn request_key(scope_id: &str, query: &str, search_pdf_text: bool) -> String {
    request_key_for_versions(
        scope_id, query, search_pdf_text, CACHE_PROVIDER_VERSION, CACHE_PARSER_VERSION
    )
}

/// Builds a versioned key so provider or parser upgrades cannot reuse old snapshots.
fn request_key_for_versions(
    scope_id: &str,
    query: &str,
    search_pdf_text: bool,
    provider_version: &str,
    parser_version: u32,
) -> String {
    super::sha256_hex(format!(
        "UJANI-LOCAL-SEARCH-CACHE-V2|scope={scope_id}|query={query}|pdf_text={search_pdf_text}|provider={provider_version}|parser={parser_version}"
    ).as_bytes())
}

/// Applies TTL, negative-result expiry, recent-query bounds and LRU/byte limits.
fn trim_cache(db: &Connection, settings: &CacheSettings, now: i64) -> Result<(), String> {
    if settings.retention_days > 0 {
        let cutoff = now.saturating_sub(settings.retention_days.saturating_mul(86_400));
        db.execute("DELETE FROM search_cache WHERE created_at < ?1", params![cutoff])
            .map_err(|error| error.to_string())?;
    }
    db.execute("DELETE FROM search_cache WHERE is_negative=1 AND created_at < ?1",
        params![now.saturating_sub(NEGATIVE_TTL_SECONDS)]).map_err(|error| error.to_string())?;
    if settings.retention_days > 0 {
        let cutoff = now.saturating_sub(settings.retention_days.saturating_mul(86_400));
        db.execute("DELETE FROM recent_searches WHERE created_at < ?1", params![cutoff])
            .map_err(|error| error.to_string())?;
    }
    db.execute("DELETE FROM recent_searches WHERE is_negative=1 AND created_at < ?1",
        params![now.saturating_sub(NEGATIVE_TTL_SECONDS)]).map_err(|error| error.to_string())?;
    db.execute("DELETE FROM recent_searches WHERE id NOT IN (SELECT id FROM recent_searches ORDER BY created_at DESC,id DESC LIMIT 20)", [])
        .map_err(|error| error.to_string())?;
    loop {
        let count: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0))
            .map_err(|error| error.to_string())?;
        let bytes: i64 = db.query_row(
            "SELECT COALESCE(SUM(length(inventory_ciphertext)+length(payload_ciphertext)),0) FROM search_cache",
            [], |row| row.get(0)
        ).map_err(|error| error.to_string())?;
        if count <= MAX_CACHE_ENTRIES && bytes <= MAX_CACHE_BYTES { break; }
        let oldest: Option<i64> = db.query_row(
            "SELECT id FROM search_cache ORDER BY last_access ASC,created_at ASC LIMIT 1",
            [], |row| row.get(0)
        ).optional().map_err(|error| error.to_string())?;
        match oldest {
            Some(id) => { db.execute("DELETE FROM search_cache WHERE id=?1", params![id]).map_err(|error| error.to_string())?; }
            None => break,
        }
    }
    db.execute("DELETE FROM approved_scopes WHERE scope_id NOT IN (SELECT DISTINCT scope_id FROM search_cache UNION SELECT DISTINCT scope_id FROM recent_searches)", [])
        .map_err(|error| error.to_string())?;
    Ok(())
}

/// Return a cached payload only when the full current metadata inventory matches exactly.
/// Any keyring, database, decryption or freshness failure is a cache miss at the call site.
pub fn load(
    app: &AppHandle,
    root: &Path,
    query: &str,
    search_pdf_text: bool,
    inventory_json: &str,
) -> Result<Option<String>, String> {
    if inventory_json.len() > MAX_CACHE_ROW_BYTES { return Ok(None); }
    let mut db = open(app)?;
    let settings = settings_from_db(&db)?;
    if !settings.enabled { return Ok(None); }
    trim_cache(&db, &settings, now_seconds()?)?;
    let key = cache_key()?;
    let scope_id = match scope_for_path(&mut db, &key, root, false) {
        Ok(Some(value)) => value,
        Ok(None) => return Ok(None),
        Err(error) if error.contains("cannot be safely represented") => return Ok(None),
        Err(error) => return Err(error),
    };
    let request_key = request_key(&scope_id, query, search_pdf_text);
    let row: Option<(i64, String, String, i64, i64)> = db.query_row(
        "SELECT id,inventory_ciphertext,payload_ciphertext,is_negative,created_at FROM search_cache WHERE scope_id=?1 AND request_key=?2",
        params![scope_id, request_key],
        |row| Ok((row.get(0)?,row.get(1)?,row.get(2)?,row.get(3)?,row.get(4)?))
    ).optional().map_err(|error| error.to_string())?;
    let Some((id, encrypted_inventory, encrypted_payload, is_negative, created_at)) = row else {
        return Ok(None);
    };
    let now = now_seconds()?;
    let expired_by_retention = settings.retention_days > 0
        && created_at < now.saturating_sub(settings.retention_days.saturating_mul(86_400));
    let expired_negative = is_negative == 1 && created_at < now.saturating_sub(NEGATIVE_TTL_SECONDS);
    if expired_by_retention || expired_negative {
        db.execute("DELETE FROM search_cache WHERE id=?1", params![id]).map_err(|error| error.to_string())?;
        return Ok(None);
    }
    let stored_inventory = decrypt(&key, &encrypted_inventory, &entry_aad(&scope_id, &request_key, "inventory"))?;
    if stored_inventory != inventory_json.as_bytes() {
        db.execute("DELETE FROM search_cache WHERE id=?1", params![id]).map_err(|error| error.to_string())?;
        return Ok(None);
    }
    let payload = decrypt(&key, &encrypted_payload, &entry_aad(&scope_id, &request_key, "payload"))?;
    let payload = String::from_utf8(payload).map_err(|_| "Cached search result is not valid UTF-8.".to_string())?;
    db.execute("UPDATE search_cache SET last_access=?1 WHERE id=?2", params![now,id])
        .map_err(|error| error.to_string())?;
    Ok(Some(payload))
}

/// Builds a receipt digest from non-sensitive operation flags only.
/// Folder paths and search phrases are excluded, not merely hashed.
fn cache_store_receipt_input(search_pdf_text: bool, is_negative: bool) -> String {
    let context = format!(
        "UJANI-LOCAL-SEARCH-CACHE-STORE-V1\0pdf_text={}\0negative={}",
        search_pdf_text,
        is_negative,
    );
    super::sha256_hex(context.as_bytes())
}

/// Persist a metadata-only result. Oversized, truncated or unavailable cache states are skipped.
/// When caching is enabled, reserve and persist a metadata-only execution receipt around the write.
fn ensure_cache_write_not_cancelled(
    cancellation: &tokio_util::sync::CancellationToken,
) -> Result<(), String> {
    if cancellation.is_cancelled() {
        Err("Search cache update cancelled by user.".into())
    } else {
        Ok(())
    }
}

/// Inputs for one optional encrypted search-cache write.
pub struct CacheStoreRequest<'a> {
    pub root: &'a Path,
    pub query: &'a str,
    pub search_pdf_text: bool,
    pub inventory_json: &'a str,
    pub payload_json: &'a str,
    pub is_negative: bool,
    pub cancellation: &'a tokio_util::sync::CancellationToken,
}

pub fn store(app: &AppHandle, request: CacheStoreRequest<'_>) -> Result<(), String> {
    let CacheStoreRequest {
        root,
        query,
        search_pdf_text,
        inventory_json,
        payload_json,
        is_negative,
        cancellation,
    } = request;
    ensure_cache_write_not_cancelled(cancellation)?;
    if inventory_json.len() > MAX_CACHE_ROW_BYTES || payload_json.len() > MAX_CACHE_ROW_BYTES {
        return Ok(());
    }

    // Cache is opt-in. Avoid reserving or persisting a receipt for the ordinary
    // disabled-cache path; recheck under the write transaction below to close
    // the race with a concurrent disable-and-clear operation.
    let enabled = {
        let db = open(app)?;
        settings_from_db(&db)?.enabled
    };
    if !enabled {
        return Ok(());
    }
    ensure_cache_write_not_cancelled(cancellation)?;

    let input_metadata = cache_store_receipt_input(search_pdf_text, is_negative);
    crate::with_local_state_receipt(app, "search_cache.store", input_metadata.as_bytes(), || {
        ensure_cache_write_not_cancelled(cancellation)?;
        let mut db = open(app)?;
        // The consent read, scope registration, upserts and eviction share one
        // IMMEDIATE transaction. Disabling cache uses the same writer lock and
        // therefore cannot be followed by a stale write that recreates the scope.
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|error| error.to_string())?;
        let settings = settings_from_db(&tx)?;
        ensure_cache_write_not_cancelled(cancellation)?;
        if !settings.enabled {
            return Ok(((), b"cache-disabled-before-write".to_vec()));
        }
        let key = cache_key()?;
        let scope_id = scope_for_path_in_transaction(&tx, &key, root, true)?
            .ok_or_else(|| "Could not register the selected local search scope.".to_string())?;
        let request_key = request_key(&scope_id, query, search_pdf_text);
        let encrypted_inventory = encrypt(&key, inventory_json.as_bytes(), &entry_aad(&scope_id, &request_key, "inventory"))?;
        let encrypted_payload = encrypt(&key, payload_json.as_bytes(), &entry_aad(&scope_id, &request_key, "payload"))?;
        let now = now_seconds()?;
        let encrypted_query = encrypt(&key, query.as_bytes(), &entry_aad(&scope_id, &request_key, "query"))?;
        tx.execute(
            "INSERT INTO search_cache(scope_id,request_key,inventory_ciphertext,payload_ciphertext,is_negative,created_at,last_access)
             VALUES(?1,?2,?3,?4,?5,?6,?6)
             ON CONFLICT(scope_id,request_key) DO UPDATE SET
               inventory_ciphertext=excluded.inventory_ciphertext,
               payload_ciphertext=excluded.payload_ciphertext,
               is_negative=excluded.is_negative,
               created_at=excluded.created_at,
               last_access=excluded.last_access",
            params![scope_id,request_key,encrypted_inventory,encrypted_payload,if is_negative {1} else {0},now]
        ).map_err(|error| error.to_string())?;
        tx.execute(
            "INSERT INTO recent_searches(scope_id,request_key,encrypted_query,is_negative,created_at,last_access)
             VALUES(?1,?2,?3,?4,?5,?5)
             ON CONFLICT(scope_id,request_key) DO UPDATE SET
               encrypted_query=excluded.encrypted_query,
               is_negative=excluded.is_negative,
               created_at=excluded.created_at,
               last_access=excluded.last_access",
            params![scope_id,request_key,encrypted_query,if is_negative {1} else {0},now]
        ).map_err(|error| error.to_string())?;
        // Eviction is part of the same cache transaction; no upsert can commit
        // while a later trim failure leaves the cache over its configured bounds.
        trim_cache(&tx, &settings, now)?;
        // If cancellation arrived during encryption/upsert/eviction, drop the
        // transaction so no optional cache state is committed.
        ensure_cache_write_not_cancelled(cancellation)?;
        tx.commit().map_err(|error| error.to_string())?;
        Ok(((), b"encrypted-cache-upserted".to_vec()))
    })
}

/// Returns cache preferences without blocking Tauri's main thread.
#[tauri::command]
pub async fn get_local_search_cache_settings(app: AppHandle) -> Result<CacheSettings, String> {
    tauri::async_runtime::spawn_blocking(move || cache_settings_read_only(&app))
        .await.map_err(|error| format!("Cache settings worker failed: {error}"))?
}

/// Filters recent encrypted phrases by retention and negative-result TTL without pruning storage.
fn load_recent_searches_read_only(
    db: &Connection,
    settings: &CacheSettings,
    key: &[u8; 32],
    now: i64,
) -> Result<Vec<RecentSearch>, String> {
    let retention_cutoff = if settings.retention_days > 0 {
        now.saturating_sub(settings.retention_days.saturating_mul(86_400))
    } else {
        i64::MIN
    };
    let negative_cutoff = now.saturating_sub(NEGATIVE_TTL_SECONDS);
    let mut statement = db.prepare(
        "SELECT r.scope_id,r.request_key,r.encrypted_query,r.created_at,s.encrypted_path
         FROM recent_searches r JOIN approved_scopes s ON s.scope_id=r.scope_id
         WHERE r.created_at >= ?1 AND (r.is_negative=0 OR r.created_at >= ?2)
         ORDER BY r.created_at DESC,r.id DESC LIMIT 20"
    ).map_err(|error| error.to_string())?;
    let rows = statement.query_map(params![retention_cutoff, negative_cutoff], |row| Ok((
        row.get::<_,String>(0)?, row.get::<_,String>(1)?, row.get::<_,String>(2)?,
        row.get::<_,i64>(3)?, row.get::<_,String>(4)?
    ))).map_err(|error| error.to_string())?;
    let mut recent = Vec::new();
    for row in rows {
        let (scope_id, request_key, encrypted_query, created_at, encrypted_path) =
            row.map_err(|error| error.to_string())?;
        let Some(path) = decrypt(key, &encrypted_path, &scope_aad(&scope_id)).ok()
            .and_then(|bytes| String::from_utf8(bytes).ok()) else { continue; };
        let path = PathBuf::from(path);
        if !path.is_dir() || fs::canonicalize(&path).ok().as_deref() != Some(path.as_path()) {
            continue;
        }
        let query = decrypt(key, &encrypted_query, &entry_aad(&scope_id, &request_key, "query"))
            .ok().and_then(|bytes| String::from_utf8(bytes).ok());
        if let Some(query) = query { recent.push(RecentSearch { query, created_at }); }
    }
    Ok(recent)
}

/// Read-only UI history query. Retention is enforced by filtering, not by deleting on read.
#[tauri::command]
pub async fn list_recent_local_searches(app: AppHandle) -> Result<Vec<RecentSearch>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut path: PathBuf = app.path().app_data_dir()
            .map_err(|error| format!("Could not locate UJANI app data directory: {error}"))?;
        path.push("local-search-cache.sqlite3");
        let Some(db) = open_existing_cache_read_only(&path)? else { return Ok(Vec::new()); };
        let settings = read_only_settings_from_db(&db)?;
        if !settings.enabled { return Ok(Vec::new()); }
        let now = now_seconds()?;
        let has_rows: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM recent_searches)", [], |row| row.get(0)
        ).map_err(|error| error.to_string())?;
        if !has_rows { return Ok(Vec::new()); }
        let key = cache_key_existing()?;
        load_recent_searches_read_only(&db, &settings, &key, now)
    }).await.map_err(|error| format!("Recent-search worker failed: {error}"))?
}

/// Persists user cache preferences and immediately purges entries when caching is disabled.
#[tauri::command]
pub async fn set_local_search_cache_settings(
    app: AppHandle,
    enabled: bool,
    retention_days: i64,
) -> Result<CacheSettings, String> {
    if !ALLOWED_RETENTION_DAYS.contains(&retention_days) {
        return Err("Choose 7, 30, 90 days, or Until cleared.".into());
    }

    // The webview checkbox is a usability affordance, not the authorization boundary.
    // Read the prior state without initializing or modifying SQLite, then require a
    // native Yes/No decision before the first opt-in can reserve a receipt or write data.
    let was_enabled = if enabled {
        let inspect_app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            cache_enabled_without_mutation(&inspect_app)
        })
        .await
        .map_err(|error| format!("Cache settings inspection worker failed: {error}"))??
    } else {
        false
    };
    let consent_granted = if cache_enable_confirmation_required(was_enabled, enabled) {
        let approved = crate::native_consent::confirm_native(
            &app,
            "Enable encrypted local search cache",
            cache_enable_confirmation_message(retention_days),
            tokio_util::sync::CancellationToken::new(),
            Duration::from_secs(120),
        )
        .await;
        if !approved {
            return Err(
                "The native confirmation was declined, cancelled or expired; search caching remains off."
                    .into(),
            );
        }
        true
    } else {
        false
    };

    let input_metadata = serde_json::to_vec(&(enabled, retention_days))
        .map_err(|error| format!("Could not encode cache settings audit metadata: {error}"))?;
    tauri::async_runtime::spawn_blocking(move || {
        crate::with_local_state_receipt(
            &app,
            "search_cache.settings.update",
            &input_metadata,
            || {
                let mut db = open(&app)?;
                let tx = db
                    .transaction_with_behavior(TransactionBehavior::Immediate)
                    .map_err(|error| error.to_string())?;
                let current = settings_from_db(&tx)?;
                // A concurrent disable between the read-only check and this transaction
                // must not turn an old "already enabled" observation into a fresh opt-in.
                if enabled && !current.enabled && !consent_granted {
                    return Err(
                        "Search caching was disabled before this update; a fresh native confirmation is required."
                            .into(),
                    );
                }
                tx.execute(
                    "UPDATE cache_settings SET value=?1 WHERE key='enabled'",
                    params![if enabled { "true" } else { "false" }],
                )
                .map_err(|error| error.to_string())?;
                tx.execute(
                    "UPDATE cache_settings SET value=?1 WHERE key='retention_days'",
                    params![retention_days.to_string()],
                )
                .map_err(|error| error.to_string())?;
                if !enabled {
                    tx.execute("DELETE FROM search_cache", [])
                        .map_err(|error| error.to_string())?;
                    tx.execute("DELETE FROM recent_searches", [])
                        .map_err(|error| error.to_string())?;
                    tx.execute("DELETE FROM approved_scopes", [])
                        .map_err(|error| error.to_string())?;
                } else {
                    let settings = settings_from_db(&tx)?;
                    trim_cache(&tx, &settings, now_seconds()?)?;
                }
                tx.commit().map_err(|error| error.to_string())?;
                let settings = settings_from_db(&db)?;
                let output = serde_json::to_vec(&settings)
                    .map_err(|error| format!("Could not encode cache settings receipt metadata: {error}"))?;
                Ok((settings, output))
            },
        )
    })
    .await
    .map_err(|error| format!("Cache preference worker failed: {error}"))?
}

/// Clears cached results, encrypted recent-query history and approved folder-scope records.
#[tauri::command]
pub async fn clear_local_search_cache(app: AppHandle) -> Result<(), String> {
    let approved = crate::native_consent::confirm_native(
        &app,
        "Clear local search cache",
        "Clear UJANI's locally stored search results, recent search history and approved folder-scope records? This affects only UJANI's local cache; it does not delete your original files or models. This action cannot be undone.\n\nApprove this one-time deletion?".to_string(),
        tokio_util::sync::CancellationToken::new(),
        Duration::from_secs(120),
    )
    .await;
    if !approved {
        return Err("Local search-cache clearing was declined, cancelled or timed out. No data was changed.".into());
    }

    tauri::async_runtime::spawn_blocking(move || {
        crate::with_local_state_receipt(
            &app,
            "search_cache.clear",
            b"user-requested-cache-clear",
            || {
                let mut db = open(&app)?;
                let tx = db
                    .transaction_with_behavior(TransactionBehavior::Immediate)
                    .map_err(|error| error.to_string())?;
                tx.execute("DELETE FROM search_cache", [])
                    .map_err(|error| error.to_string())?;
                tx.execute("DELETE FROM recent_searches", [])
                    .map_err(|error| error.to_string())?;
                tx.execute("DELETE FROM approved_scopes", [])
                    .map_err(|error| error.to_string())?;
                tx.commit().map_err(|error| error.to_string())?;
                Ok(((), b"cache-cleared".to_vec()))
            },
        )
    })
    .await
    .map_err(|error| format!("Cache clear worker failed: {error}"))?
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> [u8; 32] {
        crate::os_random_bytes::<32>().expect("OS CSPRNG should be available in tests")
    }

    #[test]
    fn encrypted_values_are_authenticated_and_context_bound() {
        let key = key();
        let aad = entry_aad("scope-a", "request-a", "payload");
        let encrypted = encrypt(&key, b"private file metadata", &aad).unwrap();
        assert_eq!(decrypt(&key, &encrypted, &aad).unwrap(), b"private file metadata");
        assert!(decrypt(&key, &encrypted, &entry_aad("scope-b", "request-a", "payload")).is_err());
        assert!(decrypt(&key, &encrypted, &entry_aad("scope-a", "request-a", "inventory")).is_err());
        let query_aad = entry_aad("scope-a", "request-a", "query");
        let encrypted_query = encrypt(&key, b"private search phrase", &query_aad).unwrap();
        assert_eq!(decrypt(&key, &encrypted_query, &query_aad).unwrap(), b"private search phrase");
        assert!(decrypt(&key, &encrypted_query, &entry_aad("scope-b", "request-a", "query")).is_err());
    }

    /// Confirms receipt digests depend only on non-sensitive cache-operation flags.
    #[test]
    fn cache_store_receipt_input_uses_only_non_sensitive_flags() {
        let digest = cache_store_receipt_input(false, false);
        assert_eq!(digest.len(), 64);
        assert_eq!(digest, cache_store_receipt_input(false, false));
        assert_ne!(digest, cache_store_receipt_input(true, false));
        assert_ne!(digest, cache_store_receipt_input(false, true));
    }

    #[test]
    fn cache_keys_are_isolated_by_scope_query_preferences_and_versions() {
        let first = request_key("scope-a", "invoice", false);
        assert_ne!(first, request_key("scope-b", "invoice", false));
        assert_ne!(first, request_key("scope-a", "invoice", true));
        assert_ne!(first, request_key("scope-a", "contract", false));
        assert_ne!(
            first,
            request_key_for_versions("scope-a", "invoice", false, CACHE_PROVIDER_VERSION, CACHE_PARSER_VERSION + 1)
        );
        assert_ne!(
            first,
            request_key_for_versions("scope-a", "invoice", false, "new-provider", CACHE_PARSER_VERSION)
        );
    }

    /// Ensures deleting a user-approved scope cascades to both cached results and recent queries.
    /// Verifies a cache miss never creates a durable folder-scope record.
    #[test]
    fn cache_lookup_does_not_register_a_scope_until_a_result_is_stored() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-cache-scope-{unique}"));
        fs::create_dir_all(&root).unwrap();
        let mut db = memory_db();
        let key = key();
        assert_eq!(scope_for_path(&mut db, &key, &root, false).unwrap(), None);
        let count: i64 = db.query_row("SELECT COUNT(*) FROM approved_scopes", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 0);
        let created = scope_for_path(&mut db, &key, &root, true).unwrap().unwrap();
        assert_eq!(scope_for_path(&mut db, &key, &root, false).unwrap(), Some(created));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn removing_a_scope_invalidates_all_associated_cache_and_history() {
        let db = memory_db();
        insert_scope(&db, "revoked-scope");
        insert_cache_row(&db, "revoked-scope", "request", 10, 10, false, 8);
        db.execute(
            "INSERT INTO recent_searches(scope_id,request_key,encrypted_query,is_negative,created_at,last_access)
             VALUES('revoked-scope','request','encrypted',0,10,10)", []
        ).unwrap();
        db.execute("DELETE FROM approved_scopes WHERE scope_id='revoked-scope'", []).unwrap();
        let cached: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0)).unwrap();
        let recent: i64 = db.query_row("SELECT COUNT(*) FROM recent_searches", [], |row| row.get(0)).unwrap();
        assert_eq!(cached, 0);
        assert_eq!(recent, 0);
    }

    fn memory_db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        db
    }

    fn insert_scope(db: &Connection, scope_id: &str) {
        db.execute(
            "INSERT INTO approved_scopes(scope_id,encrypted_path,created_at) VALUES(?1,'ciphertext',1)",
            params![scope_id],
        ).unwrap();
    }

    fn insert_cache_row(
        db: &Connection,
        scope_id: &str,
        request_key: &str,
        created_at: i64,
        last_access: i64,
        is_negative: bool,
        bytes_per_blob: usize,
    ) {
        let blob = "x".repeat(bytes_per_blob);
        db.execute(
            "INSERT INTO search_cache(scope_id,request_key,inventory_ciphertext,payload_ciphertext,is_negative,created_at,last_access)
             VALUES(?1,?2,?3,?3,?4,?5,?6)",
            params![scope_id,request_key,blob,if is_negative {1} else {0},created_at,last_access],
        ).unwrap();
    }

    fn test_settings(retention_days: i64) -> CacheSettings {
        CacheSettings { enabled: true, retention_days, max_entries: MAX_CACHE_ENTRIES, max_bytes: MAX_CACHE_BYTES }
    }

    #[test]
    fn cache_and_recent_search_history_are_off_until_explicit_opt_in() {
        let db = memory_db();
        assert!(!settings_from_db(&db).unwrap().enabled);

        // Simulate a version-1 installation where caching was enabled by default.
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        insert_scope(&db, "legacy-scope");
        insert_cache_row(&db, "legacy-scope", "legacy-request", 10, 10, false, 8);
        db.execute(
            "INSERT INTO recent_searches(scope_id,request_key,encrypted_query,is_negative,created_at,last_access)
             VALUES('legacy-scope','legacy-request','encrypted',0,10,10)", []
        ).unwrap();
        db.execute_batch("PRAGMA user_version=1;").unwrap();

        initialize(&db).unwrap();
        assert!(!settings_from_db(&db).unwrap().enabled);
        let cached: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0)).unwrap();
        let recent: i64 = db.query_row("SELECT COUNT(*) FROM recent_searches", [], |row| row.get(0)).unwrap();
        let scopes: i64 = db.query_row("SELECT COUNT(*) FROM approved_scopes", [], |row| row.get(0)).unwrap();
        assert_eq!(cached, 0);
        assert_eq!(recent, 0);
        assert_eq!(scopes, 0);
    }

    #[test]
    fn failed_privacy_migration_rolls_back_data_and_schema_version() {
        let db = memory_db();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        insert_scope(&db, "legacy-scope");
        insert_cache_row(&db, "legacy-scope", "legacy-request", 10, 10, false, 8);
        db.execute(
            "INSERT INTO recent_searches(scope_id,request_key,encrypted_query,is_negative,created_at,last_access)
             VALUES('legacy-scope','legacy-request','encrypted',0,10,10)", []
        ).unwrap();
        db.execute_batch(
            "PRAGMA user_version=1;
             CREATE TRIGGER reject_legacy_scope_delete BEFORE DELETE ON approved_scopes
             BEGIN SELECT RAISE(ABORT, 'simulated migration failure'); END;"
        ).unwrap();

        assert!(initialize(&db).is_err());
        let enabled: String = db.query_row(
            "SELECT value FROM cache_settings WHERE key='enabled'", [], |row| row.get(0)
        ).unwrap();
        let cached: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0)).unwrap();
        let recent: i64 = db.query_row("SELECT COUNT(*) FROM recent_searches", [], |row| row.get(0)).unwrap();
        let scopes: i64 = db.query_row("SELECT COUNT(*) FROM approved_scopes", [], |row| row.get(0)).unwrap();
        let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        assert_eq!(enabled, "true");
        assert_eq!(cached, 1);
        assert_eq!(recent, 1);
        assert_eq!(scopes, 1);
        assert_eq!(version, 1);
    }

    #[test]
    fn retention_expiry_and_negative_ttl_are_enforced() {
        let db = memory_db();
        insert_scope(&db, "scope");
        let now = 100 * 86_400;
        insert_cache_row(&db, "scope", "old-positive", now - 31 * 86_400, 1, false, 8);
        insert_cache_row(&db, "scope", "old-negative", now - 2 * 86_400, 2, true, 8);
        insert_cache_row(&db, "scope", "fresh-positive", now - 86_400, 3, false, 8);
        trim_cache(&db, &test_settings(30), now).unwrap();
        let count: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 1);
        let key: String = db.query_row("SELECT request_key FROM search_cache", [], |row| row.get(0)).unwrap();
        assert_eq!(key, "fresh-positive");

        // Until-cleared keeps positive entries, but negative results still expire.
        insert_cache_row(&db, "scope", "year-old-positive", now - 365 * 86_400, 4, false, 8);
        insert_cache_row(&db, "scope", "stale-negative", now - 86_401, 5, true, 8);
        trim_cache(&db, &test_settings(0), now).unwrap();
        let year_old: i64 = db.query_row(
            "SELECT COUNT(*) FROM search_cache WHERE request_key='year-old-positive'", [], |row| row.get(0)
        ).unwrap();
        let stale_negative: i64 = db.query_row(
            "SELECT COUNT(*) FROM search_cache WHERE request_key='stale-negative'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(year_old, 1);
        assert_eq!(stale_negative, 0);
    }

    #[test]
    fn lru_and_byte_limits_evict_oldest_entries() {
        let db = memory_db();
        insert_scope(&db, "scope");
        let now = 10_000_000;
        for index in 0..51 {
            insert_cache_row(&db, "scope", &format!("entry-{index}"), now, index, false, 4);
        }
        trim_cache(&db, &test_settings(0), now).unwrap();
        let count: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0)).unwrap();
        let oldest: i64 = db.query_row("SELECT MIN(last_access) FROM search_cache", [], |row| row.get(0)).unwrap();
        assert_eq!(count, MAX_CACHE_ENTRIES);
        assert_eq!(oldest, 1);

        db.execute("DELETE FROM search_cache", []).unwrap();
        for index in 0..3 {
            insert_cache_row(&db, "scope", &format!("large-{index}"), now, index, false, 2 * 1024 * 1024);
        }
        trim_cache(&db, &test_settings(0), now).unwrap();
        let bytes: i64 = db.query_row(
            "SELECT COALESCE(SUM(length(inventory_ciphertext)+length(payload_ciphertext)),0) FROM search_cache",
            [], |row| row.get(0)
        ).unwrap();
        assert!(bytes <= MAX_CACHE_BYTES);
        let remaining: i64 = db.query_row("SELECT COUNT(*) FROM search_cache", [], |row| row.get(0)).unwrap();
        assert_eq!(remaining, 2);
    }

    #[test]
    fn newer_cache_schema_is_rejected_without_schema_or_settings_mutation() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE future_table(value TEXT); INSERT INTO future_table VALUES('preserve'); PRAGMA user_version=3;").unwrap();
        let before: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table'", [], |row| row.get(0)).unwrap();
        let error = initialize(&db).unwrap_err();
        assert!(error.contains("newer than this UJANI build"));
        let after: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table'", [], |row| row.get(0)).unwrap();
        let settings: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name='cache_settings'", [], |row| row.get(0)).unwrap();
        let preserved: String = db.query_row("SELECT value FROM future_table", [], |row| row.get(0)).unwrap();
        assert_eq!(after, before);
        assert_eq!(settings, 0);
        assert_eq!(preserved, "preserve");
    }

    #[test]
    fn corrupted_disposable_cache_database_is_rebuilt() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("ujani-cache-corrupt-{unique}"));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("local-search-cache.sqlite3");
        fs::write(&path, b"not a sqlite database").unwrap();
        let db = open_database(&path).unwrap();
        let check: String = db.query_row("PRAGMA quick_check", [], |row| row.get(0)).unwrap();
        assert_eq!(check, "ok");
        drop(db);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn newer_cache_file_is_preserved_for_forward_compatibility() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("ujani-cache-newer-{unique}"));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("local-search-cache.sqlite3");
        let db = Connection::open(&path).unwrap();
        db.execute_batch("CREATE TABLE future_table(value TEXT); INSERT INTO future_table VALUES('preserve'); PRAGMA user_version=3;").unwrap();
        let tables_before: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table'", [], |row| row.get(0)).unwrap();
        drop(db);
        let error = open_database(&path).unwrap_err();
        assert!(error.contains("newer than this UJANI build"));
        assert!(path.exists());
        let db = Connection::open(&path).unwrap();
        let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        let tables_after: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table'", [], |row| row.get(0)).unwrap();
        let cache_settings: i64 = db.query_row("SELECT COUNT(*) FROM sqlite_master WHERE name='cache_settings'", [], |row| row.get(0)).unwrap();
        let preserved: String = db.query_row("SELECT value FROM future_table", [], |row| row.get(0)).unwrap();
        assert_eq!(version, 3);
        assert_eq!(tables_after, tables_before);
        assert_eq!(cache_settings, 0);
        assert_eq!(preserved, "preserve");
        drop(db);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn retention_choices_are_explicit_and_bounded() {
        assert_eq!(ALLOWED_RETENTION_DAYS, [0, 7, 30, 90]);
        assert_eq!(NEGATIVE_TTL_SECONDS, 86_400);
        assert_eq!(MAX_CACHE_ENTRIES, 50);
        assert_eq!(MAX_CACHE_BYTES, 10 * 1024 * 1024);
    }
    #[test]
    fn read_only_cache_consent_check_never_creates_a_missing_database() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("ujani-cache-consent-{unique}"));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("local-search-cache.sqlite3");
        assert!(!cache_enabled_from_path(&path).unwrap());
        assert!(!path.exists());

        let db = Connection::open(&path).unwrap();
        initialize(&db).unwrap();
        drop(db);
        assert!(!cache_enabled_from_path(&path).unwrap());

        let db = Connection::open(&path).unwrap();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        drop(db);
        assert!(cache_enabled_from_path(&path).unwrap());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn cache_settings_read_only_path_does_not_create_missing_storage_and_reads_values() {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("ujani-cache-readonly-settings-{unique}"));
        fs::create_dir_all(&directory).unwrap();
        let path = directory.join("local-search-cache.sqlite3");

        let defaults = cache_settings_from_path(&path).unwrap().unwrap_or_else(default_cache_settings);
        assert!(!defaults.enabled);
        assert_eq!(defaults.retention_days, 30);
        assert_eq!(defaults.max_entries, MAX_CACHE_ENTRIES);
        assert_eq!(defaults.max_bytes, MAX_CACHE_BYTES);
        assert!(!path.exists(), "read-only settings inspection must not create the DB");

        let db = open_database(&path).unwrap();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        db.execute("UPDATE cache_settings SET value='7' WHERE key='retention_days'", []).unwrap();
        drop(db);

        let observed = cache_settings_from_path(&path).unwrap().unwrap();
        assert!(observed.enabled);
        assert_eq!(observed.retention_days, 7);
        assert_eq!(observed.max_entries, MAX_CACHE_ENTRIES);
        assert_eq!(observed.max_bytes, MAX_CACHE_BYTES);
        let read_only = open_existing_cache_read_only(&path).unwrap().unwrap();
        assert!(read_only.execute("UPDATE cache_settings SET value='false' WHERE key='enabled'", []).is_err());
        drop(read_only);
        assert!(cache_settings_from_path(&path).unwrap().unwrap().enabled);
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn read_only_cache_open_rejects_symlink_without_touching_target() {
        use std::os::unix::fs::symlink;

        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let directory = std::env::temp_dir().join(format!("ujani-cache-symlink-{unique}"));
        fs::create_dir_all(&directory).unwrap();
        let target = directory.join("outside-cache.sqlite3");
        let link = directory.join("local-search-cache.sqlite3");

        let db = Connection::open(&target).unwrap();
        initialize(&db).unwrap();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        drop(db);

        symlink(&target, &link).unwrap();
        assert!(read_only_cache_open_flags().contains(OpenFlags::SQLITE_OPEN_NOFOLLOW));
        assert!(Connection::open_with_flags(&link, read_only_cache_open_flags()).is_err());
        let error = open_existing_cache_read_only(&link).unwrap_err();
        assert!(error.contains("must not be a symbolic link"), "{error}");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());

        let target_db = Connection::open_with_flags(&target, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let enabled: String = target_db.query_row(
            "SELECT value FROM cache_settings WHERE key='enabled'", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(enabled, "true", "rejecting the link must not modify its target");
        drop(target_db);
        fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn read_only_cache_open_resolves_os_managed_parent_directory_aliases() {
        use std::os::unix::fs::symlink;

        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-cache-parent-alias-{unique}"));
        let real_directory = root.join("real");
        let alias_directory = root.join("alias");
        fs::create_dir_all(&real_directory).unwrap();
        symlink(&real_directory, &alias_directory).unwrap();

        let database = real_directory.join("local-search-cache.sqlite3");
        let db = Connection::open(&database).unwrap();
        initialize(&db).unwrap();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        drop(db);

        let aliased_path = alias_directory.join("local-search-cache.sqlite3");
        let settings = cache_settings_from_path(&aliased_path).unwrap().unwrap();
        assert!(settings.enabled, "parent alias resolution must preserve read-only settings");

        // The final database component remains protected: replacing it with a
        // symlink is rejected even when its parent directory is canonicalized.
        let target = real_directory.join("outside.sqlite3");
        let target_db = Connection::open(&target).unwrap();
        initialize(&target_db).unwrap();
        drop(target_db);
        fs::remove_file(&database).unwrap();
        symlink(&target, &database).unwrap();
        assert!(cache_settings_from_path(&aliased_path).is_err());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn read_only_cache_settings_do_not_infer_consent_from_legacy_schema() {
        let db = memory_db();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        db.execute_batch("PRAGMA user_version=1;").unwrap();

        let settings = read_only_settings_from_db(&db).unwrap();
        assert!(!settings.enabled, "legacy implicit opt-in must not be exposed as consent");
        assert_eq!(settings.retention_days, 30);
        let version: i64 = db.query_row("PRAGMA user_version", [], |row| row.get(0)).unwrap();
        let enabled: String = db.query_row("SELECT value FROM cache_settings WHERE key='enabled'", [], |row| row.get(0)).unwrap();
        assert_eq!(version, 1, "read-only inspection must not run the migration");
        assert_eq!(enabled, "true", "legacy data/settings are left untouched until a mutating operation");
    }

    #[test]
    fn recent_search_read_only_query_filters_expired_entries_without_pruning() {
        let db = memory_db();
        db.execute("UPDATE cache_settings SET value='true' WHERE key='enabled'", []).unwrap();
        db.execute("UPDATE cache_settings SET value='7' WHERE key='retention_days'", []).unwrap();
        let key = key();
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-cache-recent-readonly-{unique}"));
        fs::create_dir_all(&root).unwrap();
        let canonical_root = fs::canonicalize(&root).unwrap();
        let scope_id = "scope-readonly";
        let encrypted_path = encrypt(&key, canonical_root.to_string_lossy().as_bytes(), &scope_aad(scope_id)).unwrap();
        db.execute(
            "INSERT INTO approved_scopes(scope_id,encrypted_path,created_at) VALUES(?1,?2,1)",
            params![scope_id, encrypted_path],
        ).unwrap();
        let now = 100 * 86_400_i64;
        let add_recent = |request_key: &str, query: &str, created_at: i64, is_negative: bool| {
            let encrypted_query = encrypt(&key, query.as_bytes(), &entry_aad(scope_id, request_key, "query")).unwrap();
            db.execute(
                "INSERT INTO recent_searches(scope_id,request_key,encrypted_query,is_negative,created_at,last_access)
                 VALUES(?1,?2,?3,?4,?5,?5)",
                params![scope_id, request_key, encrypted_query, if is_negative {1} else {0}, created_at],
            ).unwrap();
        };
        add_recent("fresh-positive", "fresh positive", now - 2 * 86_400, false);
        add_recent("old-positive", "old positive", now - 8 * 86_400, false);
        add_recent("stale-negative", "stale negative", now - 2 * 86_400, true);
        add_recent("fresh-negative", "fresh negative", now - 3_600, true);

        let settings = settings_from_db(&db).unwrap();
        let before: i64 = db.query_row("SELECT COUNT(*) FROM recent_searches", [], |row| row.get(0)).unwrap();
        let results = load_recent_searches_read_only(&db, &settings, &key, now).unwrap();
        assert_eq!(results.iter().map(|item| item.query.as_str()).collect::<Vec<_>>(),
            vec!["fresh negative", "fresh positive"]);
        let after: i64 = db.query_row("SELECT COUNT(*) FROM recent_searches", [], |row| row.get(0)).unwrap();
        assert_eq!(before, after, "read-only recent-search query must not prune rows");

        let until_cleared = test_settings(0);
        let all_positive = load_recent_searches_read_only(&db, &until_cleared, &key, now).unwrap();
        assert!(all_positive.iter().any(|item| item.query == "old positive"));
        assert!(!all_positive.iter().any(|item| item.query == "stale negative"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn cache_write_cancellation_is_fail_closed() {
        let cancellation = tokio_util::sync::CancellationToken::new();
        assert!(ensure_cache_write_not_cancelled(&cancellation).is_ok());
        cancellation.cancel();
        assert!(ensure_cache_write_not_cancelled(&cancellation).is_err());
    }

    #[test]
    fn cache_settings_and_recent_search_commands_are_read_only() {
        let source = include_str!("search_cache.rs");
        let settings_start = source.find("async fn get_local_search_cache_settings").unwrap();
        let settings_end = source[settings_start..].find("fn load_recent_searches_read_only")
            .map(|offset| settings_start + offset).unwrap();
        let settings_command = &source[settings_start..settings_end];
        assert!(settings_command.contains("cache_settings_read_only"));
        assert!(!settings_command.contains("open(&app)"));
        assert!(!settings_command.contains("trim_cache"));

        let helper_start = source.find("fn load_recent_searches_read_only").unwrap();
        assert!(!source[helper_start - 32..helper_start].contains("#[tauri::command]"));

        let recent_start = source.find("pub async fn list_recent_local_searches").unwrap();
        assert!(source[recent_start - 32..recent_start].contains("#[tauri::command]"));
        let recent_end = source[recent_start..].find("/// Persists user cache preferences")
            .map(|offset| recent_start + offset).unwrap();
        let recent_command = &source[recent_start..recent_end];
        assert!(recent_command.contains("open_existing_cache_read_only"));
        assert!(recent_command.contains("cache_key_existing"));
        assert!(!recent_command.contains("open(&app)"));
        assert!(!recent_command.contains("trim_cache"));
        assert!(!recent_command.contains("cache_key()?"));
    }

    #[test]
    fn native_cache_confirmation_discloses_encryption_retention_and_local_only_scope() {
        let message = cache_enable_confirmation_message(0);
        assert!(message.contains("AES-256-GCM"));
        assert!(message.contains("operating-system credential vault"));
        assert!(message.contains("No-result searches expire after 24 hours"));
        assert!(message.contains("not sent to a cloud service"));
        assert!(message.contains("until cleared"));
    }

    #[test]
    fn native_confirmation_is_required_only_for_the_off_to_on_transition() {
        assert!(!cache_enable_confirmation_required(false, false));
        assert!(cache_enable_confirmation_required(false, true));
        assert!(!cache_enable_confirmation_required(true, true));
        assert!(!cache_enable_confirmation_required(true, false));
    }

    #[test]
    fn native_cache_confirmation_precedes_receipt_reservation_and_settings_write() {
        let source = include_str!("search_cache.rs");
        let start = source.find("pub async fn set_local_search_cache_settings(").unwrap();
        let end = source[start..]
            .find("\n#[tauri::command]")
            .map(|offset| start + offset)
            .unwrap();
        let command = &source[start..end];
        let inspect = command.find("cache_enabled_without_mutation").unwrap();
        let confirmation = command.find("confirm_native").unwrap();
        let receipt = command.find("with_local_state_receipt").unwrap();
        let write = command.find("UPDATE cache_settings").unwrap();

        assert!(
            inspect < confirmation,
            "prior opt-in state must be read before deciding whether to prompt"
        );
        assert!(
            confirmation < receipt,
            "native consent must precede receipt reservation"
        );
        assert!(
            receipt < write,
            "receipt reservation must precede persistent settings mutation"
        );
        assert!(
            command.contains("!current.enabled && !consent_granted"),
            "the transaction must recheck the off-to-on transition after the native dialog"
        );
    }

}


#[cfg(test)]
mod cache_command_boundary_tests {
    const SOURCE: &str = include_str!("search_cache.rs");

    #[test]
    fn destructive_cache_clear_requires_consent_and_receipt_before_transactional_deletion() {
        let start = SOURCE
            .find("pub async fn clear_local_search_cache(")
            .expect("cache clear command must exist");
        let tail = &SOURCE[start..];
        let end = tail
            .find("\n#[tauri::command]")
            .unwrap_or(tail.len());
        let command = &tail[..end];
        let markers = [
            "confirm_native(",
            "with_local_state_receipt(",
            "let mut db = open(&app)?;",
            "transaction_with_behavior(TransactionBehavior::Immediate)",
            "DELETE FROM search_cache",
            "DELETE FROM recent_searches",
            "DELETE FROM approved_scopes",
            "tx.commit()",
        ];
        let mut previous = 0;
        for marker in markers {
            let offset = command[previous..]
                .find(marker)
                .unwrap_or_else(|| panic!("expected {marker:?} after byte {previous}"));
            previous += offset + marker.len();
        }
        assert!(command.contains("No data was changed"));
    }
}
