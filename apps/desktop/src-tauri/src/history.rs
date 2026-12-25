//! Optional local SQLite task history. Recording is disabled by default.
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::{fs, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager}; 
use aes_gcm::{aead::{Aead, KeyInit, Payload}, Aes256Gcm, Nonce};
use base64::{engine::general_purpose::STANDARD as B64, Engine as _};
use zeroize::Zeroizing;

const KEYRING_SERVICE: &str = "org.ujani.publicai";
const KEYRING_USER: &str = "local-history-v1";
const ENCRYPTED_PREFIX: &str = "ujani:v1:";
const ENC_V2: &str = "ujani:v2:";
const ENC_V3: &str = "ujani:v3:";


const RETENTION_SECONDS: i64 = 30 * 24 * 60 * 60;
const MAX_ENTRIES: i64 = 100;
const MAX_PROMPT: usize = 32 * 1024;
const MAX_OUTPUT: usize = 2 * 1024 * 1024;
const MAX_STORED_OUTPUT: usize = 64 * 1024;

fn validate_history_values(
 prompt: &str,
 output: &str,
 mode: &str,
 model: &str,
 kind: &str,
) -> Result<(), String> {
 if prompt.trim().is_empty() || prompt.len() > MAX_PROMPT {
  return Err("History prompt must be non-empty and at most 32 KiB.".into());
 }
 if output.trim().is_empty() || output.len() > MAX_OUTPUT {
  return Err("History output must be non-empty and at most 2 MiB.".into());
 }
 for (name, value, max) in [("mode", mode, 32usize), ("model", model, 128usize), ("kind", kind, 32usize)] {
  if value.len() > max || value.chars().any(char::is_control) {
   return Err(format!("Invalid history {name}."));
  }
 }
 Ok(())
}

/// Receipt input contains only operation metadata and byte lengths, never content or content hashes.
fn history_receipt_metadata(
 mode: &str,
 model: &str,
 kind: &str,
 prompt_bytes: usize,
 output_bytes: usize,
) -> Result<Vec<u8>, String> {
 serde_json::to_vec(&(
  "history.entry.create.v1",
  mode,
  model,
  kind,
  prompt_bytes,
  output_bytes,
 ))
 .map_err(|error| format!("Could not encode history receipt metadata: {error}"))
}

#[derive(Debug, Serialize)]
pub struct HistoryEntry { pub id:i64, pub prompt:String, pub output:String, pub mode:String, pub model:String, pub kind:String, pub created_at:i64 }
#[derive(Debug, Serialize)]
pub struct HistorySettings { pub enabled:bool, pub retention_days:i64, pub max_entries:i64 }


#[cfg(target_os = "android")]
fn history_key(_db: &Connection) -> Result<Zeroizing<[u8; 32]>, String> {
    Err("Encrypted task history is disabled on Android until Android Keystore integration is validated.".into())
}

#[cfg(not(target_os = "android"))]
fn history_key(db: &Connection) -> Result<Zeroizing<[u8; 32]>, String> {
 let entry = keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
  .map_err(|e| format!("OS credential vault is unavailable; encrypted history is disabled: {e}"))?;
 match entry.get_password() {
  Ok(encoded) => {
   let encoded = Zeroizing::new(encoded);
   // Decode into caller-owned zeroizing storage so even a partially written
   // output buffer is erased if the decoder reports malformed base64.
   let mut decoded = Zeroizing::new(vec![0_u8; encoded.len()]);
   let decoded_len = B64.decode_slice(encoded.as_bytes(), &mut decoded[..])
       .map_err(|_| "Stored history key is invalid; existing history is preserved. Restore the original key through your OS credential-vault recovery process before attempting recovery.".to_string())?;
   decoded.truncate(decoded_len);
   let key: [u8; 32] = decoded.as_slice().try_into().map_err(|_| "Stored history key has an invalid length.".to_string())?;
   mark_history_key_initialized(db)?;
   Ok(Zeroizing::new(key))
  }
  Err(keyring::Error::NoEntry) => {
   let has_rows = history_has_rows(db)?;
   let key_was_initialized = history_key_was_initialized(db)?;
   let has_encrypted_rows = history_has_encrypted_rows(db)?;
   if let Some(message) = missing_history_key_error(has_rows, key_was_initialized, has_encrypted_rows) {
    return Err(message.into());
   }
   let key = Zeroizing::new(crate::os_random_bytes::<32>()?);
   let encoded = Zeroizing::new(B64.encode(*key));
   entry.set_password(encoded.as_str()).map_err(|e| format!("Could not store history key in the OS credential vault: {e}"))?;
   mark_history_key_initialized(db)?;
   Ok(key)
  }
  Err(e) => Err(format!("Could not read history key from OS credential vault: {e}")),
 }
}

fn missing_history_key_error(
 has_rows: bool,
 key_was_initialized: bool,
 has_encrypted_rows: bool,
) -> Option<&'static str> {
 if has_rows && (key_was_initialized || has_encrypted_rows) {
  Some("The OS credential vault no longer contains the key for existing history. Existing rows have been preserved and no replacement key was created. Restore the original key through your OS credential-vault recovery process; if no backup exists, the encrypted rows remain unreadable and should only be removed through an explicit history-clear action.")
 } else {
  None
 }
}

fn history_has_rows(db: &Connection) -> Result<bool, String> {
 db.query_row("SELECT EXISTS(SELECT 1 FROM task_history)", [], |row| row.get(0))
  .map_err(|error| format!("Could not inspect local history state: {error}"))
}

fn history_key_was_initialized(db: &Connection) -> Result<bool, String> {
 let value: Option<String> = db.query_row(
  "SELECT value FROM history_settings WHERE key='key_initialized'",
  [],
  |row| row.get(0),
 ).optional().map_err(|error| format!("Could not inspect history key state: {error}"))?;
 Ok(value.as_deref() == Some("true"))
}

fn mark_history_key_initialized(db: &Connection) -> Result<(), String> {
 db.execute(
  "INSERT INTO history_settings(key,value) VALUES('key_initialized','true')
   ON CONFLICT(key) DO UPDATE SET value='true'",
  [],
 ).map_err(|error| format!("Could not record history key state: {error}"))?;
 Ok(())
}

fn history_has_encrypted_rows(db: &Connection) -> Result<bool, String> {
 db.query_row(
  "SELECT EXISTS(
     SELECT 1 FROM task_history
     WHERE prompt LIKE ?1 || '%' OR output LIKE ?1 || '%'
        OR prompt LIKE ?2 || '%' OR output LIKE ?2 || '%'
        OR prompt LIKE ?3 || '%' OR output LIKE ?3 || '%'
   )",
  params![ENCRYPTED_PREFIX, ENC_V2, ENC_V3],
  |row| row.get(0),
 )
 .map_err(|error| format!("Could not inspect encrypted history state: {error}"))
}

fn legacy_row_aad(id: i64, column: &str) -> Vec<u8> {
 format!("ujani|{id}|{column}").into_bytes()
}

#[derive(Clone, Copy)]
struct HistoryMetadata<'a> {
 mode: &'a str,
 model: &'a str,
 kind: &'a str,
 created_at: i64,
}

/// Bind ciphertext to both its row/column and the plaintext metadata stored beside it.
/// Length-prefixing makes the encoding unambiguous even when a metadata value contains separators.
fn row_aad_v3(id: i64, column: &str, metadata: &HistoryMetadata<'_>) -> Vec<u8> {
 let fields = [
  id.to_string(),
  column.to_string(),
  metadata.mode.to_string(),
  metadata.model.to_string(),
  metadata.kind.to_string(),
  metadata.created_at.to_string(),
 ];
 let mut aad = b"ujani|task-history|v3".to_vec();
 for field in fields {
  aad.extend_from_slice(&(field.len() as u64).to_be_bytes());
  aad.extend_from_slice(field.as_bytes());
 }
 aad
}

fn encrypt_text(
 key: &[u8; 32],
 value: &str,
 id: i64,
 column: &str,
 metadata: &HistoryMetadata<'_>,
) -> Result<String, String> {
 let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| "Invalid history encryption key.".to_string())?;
 let nonce_bytes = crate::os_random_bytes::<12>()?;
 let nonce = Nonce::from_slice(&nonce_bytes);
 let aad = row_aad_v3(id, column, metadata);
 let encrypted = cipher.encrypt(nonce, Payload { msg: value.as_bytes(), aad: &aad })
  .map_err(|_| "Could not encrypt history value.".to_string())?;
 let mut payload = nonce_bytes.to_vec();
 payload.extend_from_slice(&encrypted);
 Ok(format!("{ENC_V3}{}", B64.encode(payload)))
}

fn decrypt_text(
 key: &[u8; 32],
 value: &str,
 id: i64,
 column: &str,
 metadata: &HistoryMetadata<'_>,
) -> Result<String, String> {
 let (encoded, version) = if let Some(v) = value.strip_prefix(ENC_V3) { (v, 3) }
  else if let Some(v) = value.strip_prefix(ENC_V2) { (v, 2) }
  else if let Some(v) = value.strip_prefix(ENCRYPTED_PREFIX) { (v, 1) }
  else { return Err("History row is not encrypted; it must be migrated before use.".into()); };
 let payload = B64.decode(encoded).map_err(|_| "Encrypted history value is corrupted.".to_string())?;
 if payload.len() < 28 { return Err("Encrypted history value is incomplete.".into()); }
 let cipher = Aes256Gcm::new_from_slice(key).map_err(|_| "Invalid history encryption key.".to_string())?;
 let (nonce, ciphertext) = payload.split_at(12);
 let plaintext = match version {
  3 => {
   let aad = row_aad_v3(id, column, metadata);
   cipher.decrypt(Nonce::from_slice(nonce), Payload { msg: ciphertext, aad: &aad })
  }
  2 => {
   let aad = legacy_row_aad(id, column);
   cipher.decrypt(Nonce::from_slice(nonce), Payload { msg: ciphertext, aad: &aad })
  }
  _ => cipher.decrypt(Nonce::from_slice(nonce), ciphertext),
 }.map_err(|_| "History authentication failed; the OS key may have changed or data was moved.".to_string())?;
 String::from_utf8(plaintext).map_err(|_| "Decrypted history text is not valid UTF-8.".into())
}

fn is_encrypted_history_value(value: &str) -> bool {
 value.starts_with("ujani:")
}

fn migrate_plaintext_rows(db: &Connection, key: &[u8; 32]) -> Result<(), String> {
 let mut statement = db.prepare(
  "SELECT id,prompt,output,mode,model,kind,created_at FROM task_history"
 ).map_err(|e| format!("Could not inspect existing history: {e}"))?;
 let rows = statement.query_map([], |row| Ok((
  row.get::<_, i64>(0)?,
  row.get::<_, String>(1)?,
  row.get::<_, String>(2)?,
  row.get::<_, String>(3)?,
  row.get::<_, String>(4)?,
  row.get::<_, String>(5)?,
  row.get::<_, i64>(6)?,
 ))).map_err(|e| e.to_string())?;
 let mut pending = Vec::new();
 for row in rows {
  let (id, prompt, output, mode, model, kind, created_at) = row.map_err(|e| e.to_string())?;
  if prompt.starts_with(ENC_V3) && output.starts_with(ENC_V3) { continue; }
  let metadata = HistoryMetadata { mode: &mode, model: &model, kind: &kind, created_at };
  // Migrate each field independently. If one legacy ciphertext is corrupt,
  // preserve it for diagnosis but still encrypt any plaintext sibling field.
  // This avoids leaving recoverable prompt/output text at rest merely because
  // the other column in the same row cannot be authenticated.
  let plain_prompt = if is_encrypted_history_value(&prompt) {
   decrypt_text(key, &prompt, id, "prompt", &metadata).ok()
  } else { Some(prompt.clone()) };
  let plain_output = if is_encrypted_history_value(&output) {
   decrypt_text(key, &output, id, "output", &metadata).ok()
  } else { Some(output.clone()) };
  let migrated_prompt = match plain_prompt {
   Some(value) => encrypt_text(key, &value, id, "prompt", &metadata)?,
   None => prompt.clone(),
  };
  let migrated_output = match plain_output {
   Some(value) => encrypt_text(key, &value, id, "output", &metadata)?,
   None => output.clone(),
  };
  if migrated_prompt != prompt || migrated_output != output {
   pending.push((id, migrated_prompt, migrated_output));
  }
 }
 drop(statement);
 let tx = db.unchecked_transaction().map_err(|e| e.to_string())?;
 for (id, prompt, output) in pending {
  tx.execute("UPDATE task_history SET prompt=?1,output=?2 WHERE id=?3", params![prompt, output, id]).map_err(|e| e.to_string())?;
 }
 tx.commit().map_err(|e| e.to_string())
}

#[allow(clippy::too_many_arguments)] // Keep persisted history fields explicit at this private DB boundary.
fn save_secure(
 db: &mut Connection,
 key: &[u8; 32],
 prompt: &str,
 output: &str,
 mode: &str,
 model: &str,
 kind: &str,
 created_at: i64,
) -> Result<i64, String> {
 if !is_enabled(db)? { return Err("Task history is disabled.".into()); }
 validate_history_values(prompt, output, mode, model, kind)?;
 let stored_output = if output.len() > MAX_STORED_OUTPUT {
  let mut boundary=MAX_STORED_OUTPUT;
  while !output.is_char_boundary(boundary) { boundary-=1; }
  format!("{}\n\n[History result truncated to 64 KiB.]",&output[..boundary])
 } else { output.to_string() };
 let tx=db.transaction().map_err(|e|e.to_string())?;
 tx.execute(
  "INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('','',?1,?2,?3,?4)",
  params![mode,model,kind,created_at],
 ).map_err(|e|e.to_string())?;
 let id=tx.last_insert_rowid();
 let metadata = HistoryMetadata { mode, model, kind, created_at };
 let encrypted_prompt=encrypt_text(key,prompt,id,"prompt",&metadata)?;
 let encrypted_output=encrypt_text(key,&stored_output,id,"output",&metadata)?;
 tx.execute(
  "UPDATE task_history SET prompt=?1,output=?2 WHERE id=?3",
  params![encrypted_prompt,encrypted_output,id],
 ).map_err(|e|e.to_string())?;
 tx.execute("DELETE FROM task_history WHERE created_at < ?1",params![created_at.saturating_sub(RETENTION_SECONDS)]).map_err(|e|e.to_string())?;
 tx.execute("DELETE FROM task_history WHERE id NOT IN (SELECT id FROM task_history ORDER BY created_at DESC,id DESC LIMIT ?1)",params![MAX_ENTRIES]).map_err(|e|e.to_string())?;
 tx.commit().map_err(|e|e.to_string())?;
 Ok(id)
}

fn list_secure(db: &Connection, key: &[u8; 32]) -> Result<Vec<HistoryEntry>, String> {
 let mut q=db.prepare(
  "SELECT id,prompt,output,mode,model,kind,created_at FROM task_history ORDER BY created_at DESC,id DESC LIMIT ?1"
 ).map_err(|e|e.to_string())?;
 let rows=q.query_map(params![MAX_ENTRIES],|r|Ok((
  r.get::<_,i64>(0)?,r.get::<_,String>(1)?,r.get::<_,String>(2)?,
  r.get::<_,String>(3)?,r.get::<_,String>(4)?,r.get::<_,String>(5)?,r.get::<_,i64>(6)?
 ))).map_err(|e|e.to_string())?;
 let mut entries=Vec::new();
 for row in rows {
  let (id,prompt,output,mode,model,kind,created_at)=row.map_err(|e|e.to_string())?;
  let metadata = HistoryMetadata { mode: &mode, model: &model, kind: &kind, created_at };
  entries.push(HistoryEntry {
   id,
   prompt: decrypt_text(key,&prompt,id,"prompt",&metadata).unwrap_or_else(|_| "[unreadable entry: key changed, metadata altered or data corrupted]".into()),
   output: decrypt_text(key,&output,id,"output",&metadata).unwrap_or_else(|_| "[unreadable entry: key changed, metadata altered or data corrupted]".into()),
   mode,model,kind,created_at
  });
 }
 Ok(entries)
}

fn now() -> Result<i64,String> { SystemTime::now().duration_since(UNIX_EPOCH).map(|d|d.as_secs() as i64).map_err(|e|e.to_string()) }

fn initialize(db:&Connection)->Result<(),String>{
 db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON; PRAGMA journal_mode=DELETE;
 CREATE TABLE IF NOT EXISTS task_history(id INTEGER PRIMARY KEY AUTOINCREMENT,prompt TEXT NOT NULL,output TEXT NOT NULL,mode TEXT NOT NULL,model TEXT NOT NULL,kind TEXT NOT NULL,created_at INTEGER NOT NULL);
 CREATE INDEX IF NOT EXISTS idx_task_history_created_at ON task_history(created_at DESC);
 CREATE TABLE IF NOT EXISTS history_settings(key TEXT PRIMARY KEY,value TEXT NOT NULL);
 INSERT OR IGNORE INTO history_settings(key,value) VALUES('enabled','false');")
 .map_err(|e|format!("Could not initialise local history: {e}"))
}
fn open(app:&AppHandle)->Result<Connection,String>{
 let mut dir:PathBuf=app.path().app_data_dir().map_err(|e|format!("Could not locate app data directory: {e}"))?;
 fs::create_dir_all(&dir).map_err(|e|format!("Could not create app data directory: {e}"))?;
 #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&dir,fs::Permissions::from_mode(0o700)).map_err(|e|e.to_string())?; }
 dir.push("task-history.sqlite3");
 let db=Connection::open(&dir).map_err(|e|format!("Could not open local history: {e}"))?;
 #[cfg(unix)] { use std::os::unix::fs::PermissionsExt; fs::set_permissions(&dir,fs::Permissions::from_mode(0o600)).map_err(|e|e.to_string())?; }
 db.busy_timeout(std::time::Duration::from_secs(3)).map_err(|e|e.to_string())?;
 initialize(&db)?;
 Ok(db)
}
fn is_enabled(db:&Connection)->Result<bool,String>{
 let value:Option<String>=db.query_row("SELECT value FROM history_settings WHERE key='enabled'",[],|r|r.get(0)).optional().map_err(|e|e.to_string())?;
 Ok(value.as_deref()==Some("true"))
}
fn settings(db: &Connection) -> Result<HistorySettings, String> {
    settings_from_optional_db(Some(db))
}

fn settings_from_optional_db(db: Option<&Connection>) -> Result<HistorySettings, String> {
    let enabled = match db {
        Some(db) => is_enabled(db)?,
        None => false,
    };
    Ok(HistorySettings {
        enabled,
        retention_days: 30,
        max_entries: MAX_ENTRIES,
    })
}

/// Read an existing history database without creating storage or running migrations.
fn settings_read_only_at_path(path: &Path) -> Result<HistorySettings, String> {
    let exists = path.try_exists()
        .map_err(|error| format!("Could not inspect local history settings: {error}"))?;
    if !exists {
        return settings_from_optional_db(None);
    }

    let db = Connection::open_with_flags(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    ).map_err(|error| format!("Could not read local history settings: {error}"))?;
    db.busy_timeout(std::time::Duration::from_secs(3))
        .map_err(|error| error.to_string())?;
    settings_from_optional_db(Some(&db))
}

fn settings_read_only(app: &AppHandle) -> Result<HistorySettings, String> {
    let mut path = app.path().app_data_dir()
        .map_err(|error| format!("Could not locate app data directory: {error}"))?;
    path.push("task-history.sqlite3");
    settings_read_only_at_path(&path)
}

fn require_history_enabled(settings: &HistorySettings) -> Result<(), String> {
    if settings.enabled {
        Ok(())
    } else {
        Err("Task history is disabled.".into())
    }
}

/// A repeated request to disable already-disabled history is a true no-op.
fn skip_disabled_history_write(settings: &HistorySettings, requested_enabled: bool) -> bool {
    !requested_enabled && !settings.enabled
}

#[cfg(test)]
fn save(db:&mut Connection,prompt:&str,output:&str,mode:&str,model:&str,kind:&str,created_at:i64)->Result<i64,String>{
 if !is_enabled(db)? { return Err("Task history is disabled.".into()); }
 validate_history_values(prompt, output, mode, model, kind)?;
 let stored_output = if output.len() > MAX_STORED_OUTPUT {
  let mut boundary = MAX_STORED_OUTPUT;
  while !output.is_char_boundary(boundary) { boundary -= 1; }
  format!("{}\n\n[History result truncated to 64 KiB.]", &output[..boundary])
 } else { output.to_string() };
 let tx=db.transaction().map_err(|e|e.to_string())?;
 tx.execute("INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES(?1,?2,?3,?4,?5,?6)",params![prompt,stored_output,mode,model,kind,created_at]).map_err(|e|e.to_string())?;
 let id=tx.last_insert_rowid();
 tx.execute("DELETE FROM task_history WHERE created_at < ?1",params![created_at.saturating_sub(RETENTION_SECONDS)]).map_err(|e|e.to_string())?;
 tx.execute("DELETE FROM task_history WHERE id NOT IN (SELECT id FROM task_history ORDER BY created_at DESC,id DESC LIMIT ?1)",params![MAX_ENTRIES]).map_err(|e|e.to_string())?;
 tx.commit().map_err(|e|e.to_string())?; Ok(id)
}
#[cfg(test)]
fn list(db:&Connection)->Result<Vec<HistoryEntry>,String>{
 let mut q=db.prepare("SELECT id,prompt,output,mode,model,kind,created_at FROM task_history ORDER BY created_at DESC,id DESC LIMIT ?1").map_err(|e|e.to_string())?;
 let rows=q.query_map(params![MAX_ENTRIES],|r|Ok(HistoryEntry{id:r.get(0)?,prompt:r.get(1)?,output:r.get(2)?,mode:r.get(3)?,model:r.get(4)?,kind:r.get(5)?,created_at:r.get(6)?})).map_err(|e|e.to_string())?;
 rows.collect::<Result<Vec<_>,_>>().map_err(|e|e.to_string())
}

#[tauri::command]
pub async fn get_task_history_settings(app: AppHandle) -> Result<HistorySettings, String> {
    tauri::async_runtime::spawn_blocking(move || settings_read_only(&app))
        .await
        .map_err(|error| format!("History settings worker failed: {error}"))?
}
#[tauri::command]
pub async fn set_task_history_enabled(
    app: AppHandle,
    enabled_value: bool,
) -> Result<HistorySettings, String> {
    // A repeated disable on a fresh install must not create app-data storage,
    // initialise SQLite or reserve a receipt merely to persist the existing default.
    if !enabled_value {
        let inspect_app = app.clone();
        let current_settings = tauri::async_runtime::spawn_blocking(move || {
            settings_read_only(&inspect_app)
        })
        .await
        .map_err(|error| format!("History settings inspection worker failed: {error}"))??;
        if skip_disabled_history_write(&current_settings, enabled_value) {
            return Ok(current_settings);
        }
    }

    // Enabling persistent prompt/result recording is a privacy-sensitive opt-in.
    // The native confirmation must precede receipt reservation, vault access,
    // legacy-row migration and the settings write. Disabling remains immediate.
    if enabled_value {
        let approved = crate::native_consent::confirm_native(
            &app,
            "Enable encrypted task history",
            "Save future task prompts and results on this device using AES-256-GCM encryption. The encryption key is held in the operating-system credential vault. UJANI keeps at most 100 entries for 30 days and does not send history to a cloud service. Any legacy plaintext history found will be migrated before recording is enabled. No history setting will change unless you approve.".to_string(),
            tokio_util::sync::CancellationToken::new(),
            std::time::Duration::from_secs(120),
        )
        .await;
        if !approved {
            return Err("Encrypted task history was not enabled because native confirmation was declined, cancelled, or timed out. No history settings were changed.".into());
        }
    }

    let input = serde_json::to_vec(&enabled_value)
        .map_err(|error| format!("Could not encode history setting audit metadata: {error}"))?;
    crate::with_local_state_receipt(&app, "history.settings.update", &input, || {
        let db = open(&app)?;
        if enabled_value {
            let key = history_key(&db)?;
            migrate_plaintext_rows(&db, &key)?;
        }
        db.execute(
            "UPDATE history_settings SET value=?1 WHERE key='enabled'",
            params![if enabled_value { "true" } else { "false" }],
        )
        .map_err(|error| error.to_string())?;
        let updated = settings(&db)?;
        let output = serde_json::to_vec(&updated)
            .map_err(|error| format!("Could not encode history setting receipt metadata: {error}"))?;
        Ok((updated, output))
    })
}

#[tauri::command]
pub fn save_task_history(
    app: AppHandle,
    prompt: String,
    output: String,
    mode: String,
    model: String,
    kind: String,
) -> Result<i64, String> {
    // Reject unbounded IPC input before any state inspection or receipt work.
    validate_history_values(&prompt, &output, &mode, &model, &kind)?;
    // A disabled or not-yet-created history store must remain read-only. Do not
    // reserve a receipt or call the create-capable open() path for a rejected save.
    let current_settings = settings_read_only(&app)?;
    require_history_enabled(&current_settings)?;
    let input = history_receipt_metadata(&mode, &model, &kind, prompt.len(), output.len())?;
    crate::with_local_state_receipt(&app, "history.entry.create", &input, || {
        let mut db = open(&app)?;
        if !is_enabled(&db)? {
            return Err("Task history is disabled.".into());
        }
        let key = history_key(&db)?;
        migrate_plaintext_rows(&db, &key)?;
        let id = save_secure(&mut db, &key, &prompt, &output, &mode, &model, &kind, now()?)?;
        Ok((id, id.to_be_bytes().to_vec()))
    })
}

#[tauri::command]
pub async fn list_task_history(app: AppHandle) -> Result<Vec<HistoryEntry>, String> {
    // SQLite, credential-vault access, bounded legacy migration and retention
    // cleanup must not execute on an async runtime worker or block the UI thread.
    tauri::async_runtime::spawn_blocking(move || list_task_history_blocking(&app))
        .await
        .map_err(|error| format!("History listing worker failed: {error}"))?
}

fn list_task_history_blocking(app: &AppHandle) -> Result<Vec<HistoryEntry>, String> {
    // A disabled-history read must not create the database or initialize its key.
    // This read-only probe has no migration or persistent side effects.
    let settings = settings_read_only(app)?;
    if !settings.enabled {
        return Ok(Vec::new());
    }

    // Listing performs bounded legacy migration and retention cleanup. Reserve an
    // audit slot before the first mutating database open; receipt metadata
    // contains no history content, identifiers, paths or key material.
    crate::with_local_state_receipt(
        app,
        "history.entry.list",
        b"history.entry.list-maintenance.v1",
        || {
            let db = open(app)?;
            if !is_enabled(&db)? {
                return Ok((Vec::new(), b"history-disabled".to_vec()));
            }
            let key = history_key(&db)?;
            migrate_plaintext_rows(&db, &key)?;
            db.execute(
                "DELETE FROM task_history WHERE created_at < ?1",
                params![now()?.saturating_sub(RETENTION_SECONDS)],
            )
            .map_err(|error| error.to_string())?;
            let entries = list_secure(&db, &key)?;
            let output_metadata = serde_json::to_vec(&entries.len())
                .map_err(|error| format!("Could not encode history-list receipt metadata: {error}"))?;
            Ok((entries, output_metadata))
        },
    )
}

#[tauri::command]
pub async fn delete_task_history(app: AppHandle, entry_id: i64) -> Result<(), String> {
    if entry_id <= 0 {
        return Err("Invalid history entry identifier.".into());
    }
    let approved = crate::native_consent::confirm_native(
        &app,
        "Delete saved history entry",
        format!("Permanently delete saved UJANI history entry {entry_id}? This removes only the selected local history record and cannot be undone.\n\nApprove this one-time deletion?"),
        tokio_util::sync::CancellationToken::new(),
        std::time::Duration::from_secs(120),
    )
    .await;
    if !approved {
        return Err("History entry deletion was declined, cancelled or timed out. No data was changed.".into());
    }
    crate::with_local_state_receipt(
        &app,
        "history.entry.delete",
        &entry_id.to_be_bytes(),
        || {
            let db = open(&app)?;
            db.execute(
                "DELETE FROM task_history WHERE id=?1",
                params![entry_id],
            )
            .map_err(|error| error.to_string())?;
            Ok(((), b"history-entry-delete-completed".to_vec()))
        },
    )
}

#[tauri::command]
pub async fn clear_task_history(app: AppHandle) -> Result<(), String> {
    let approved = crate::native_consent::confirm_native(
        &app,
        "Clear saved task history",
        "Permanently delete all locally saved UJANI task history? This does not delete your original files, models or other application data. This action cannot be undone.\n\nApprove this one-time deletion?".to_string(),
        tokio_util::sync::CancellationToken::new(),
        std::time::Duration::from_secs(120),
    )
    .await;
    if !approved {
        return Err("History clearing was declined, cancelled or timed out. No data was changed.".into());
    }
    crate::with_local_state_receipt(
        &app,
        "history.clear",
        b"user-requested-history-clear",
        || {
            let db = open(&app)?;
            db.execute("DELETE FROM task_history", [])
                .map_err(|error| error.to_string())?;
            Ok(((), b"history-clear-completed".to_vec()))
        },
    )
}

#[cfg(test)] mod tests{
 use super::*;

 fn db()->Connection{let c=Connection::open_in_memory().unwrap();initialize(&c).unwrap();c}

 #[test]
 fn settings_read_does_not_require_or_create_a_database() {
  let missing = settings_from_optional_db(None).unwrap();
  assert!(!missing.enabled);
  assert_eq!(missing.retention_days, 30);
  assert_eq!(missing.max_entries, MAX_ENTRIES);

  let db = db();
  assert!(!settings_from_optional_db(Some(&db)).unwrap().enabled);
  db.execute("UPDATE history_settings SET value='true' WHERE key='enabled'", []).unwrap();
  assert!(settings_from_optional_db(Some(&db)).unwrap().enabled);
 }

 #[test]
 fn read_only_settings_path_does_not_create_missing_storage() {
  let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
  let directory = std::env::temp_dir().join(format!("ujani-history-settings-{nonce}"));
  fs::create_dir_all(&directory).unwrap();
  let path = directory.join("task-history.sqlite3");

  let missing = settings_read_only_at_path(&path).unwrap();
  assert!(!missing.enabled);
  assert!(!path.exists(), "a settings read must not create the history database");

  let db = Connection::open(&path).unwrap();
  initialize(&db).unwrap();
  db.execute("UPDATE history_settings SET value='true' WHERE key='enabled'", []).unwrap();
  drop(db);

  assert!(settings_read_only_at_path(&path).unwrap().enabled);
  fs::remove_dir_all(directory).unwrap();
 }
 #[test]
  fn save_history_disabled_preflight_does_not_create_missing_storage() {
   let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
   let directory = std::env::temp_dir().join(format!("ujani-history-save-preflight-{nonce}"));
   fs::create_dir_all(&directory).unwrap();
   let path = directory.join("task-history.sqlite3");

   let current_settings = settings_read_only_at_path(&path).unwrap();
   assert!(require_history_enabled(&current_settings).is_err());
   assert!(!path.exists(), "a rejected history save must not create the database");

   fs::remove_dir_all(directory).unwrap();
  }

  #[test]
  fn disabling_already_disabled_history_is_a_noop_without_creating_storage() {
   let nonce = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
   let directory = std::env::temp_dir().join(format!("ujani-history-disable-noop-{nonce}"));
   let path = directory.join("task-history.sqlite3");
   let settings = settings_read_only_at_path(&path).unwrap();
   assert!(skip_disabled_history_write(&settings, false));
   assert!(!skip_disabled_history_write(&settings, true));
   assert!(!directory.exists(), "a repeated disable must not create app-data storage");
   let enabled = HistorySettings { enabled: true, ..settings };
   assert!(!skip_disabled_history_write(&enabled, false));
  }

  fn test_key()->[u8;32]{crate::os_random_bytes::<32>().expect("OS CSPRNG should be available in tests")}
 fn metadata<'a>(mode:&'a str,model:&'a str,kind:&'a str,created_at:i64)->HistoryMetadata<'a>{
  HistoryMetadata{mode,model,kind,created_at}
 }
 fn encrypt_legacy_v2(key:&[u8;32],value:&str,id:i64,column:&str)->String{
  let cipher=Aes256Gcm::new_from_slice(key).unwrap();
  let nonce_bytes=crate::os_random_bytes::<12>().expect("OS CSPRNG should be available in tests");
  let nonce=Nonce::from_slice(&nonce_bytes);
  let aad=legacy_row_aad(id,column);
  let encrypted=cipher.encrypt(nonce,Payload{msg:value.as_bytes(),aad:&aad}).unwrap();
  let mut payload=nonce_bytes.to_vec();payload.extend_from_slice(&encrypted);
  format!("{ENC_V2}{}",B64.encode(payload))
 }

 fn encrypt_legacy_v1(key:&[u8;32],value:&str)->String{
  let cipher=Aes256Gcm::new_from_slice(key).unwrap();
  let nonce_bytes=crate::os_random_bytes::<12>().expect("OS CSPRNG should be available in tests");
  let nonce=Nonce::from_slice(&nonce_bytes);
  let encrypted=cipher.encrypt(nonce,value.as_bytes()).unwrap();
  let mut payload=nonce_bytes.to_vec();payload.extend_from_slice(&encrypted);
  format!("{ENCRYPTED_PREFIX}{}",B64.encode(payload))
 }

 #[test]
 fn history_receipt_metadata_is_content_independent_and_bound_to_metadata_and_lengths() {
  let first = history_receipt_metadata("smart", "model-a", "chat", 14, 15).unwrap();
  let same_metadata = history_receipt_metadata("smart", "model-a", "chat", 14, 15).unwrap();
  assert_eq!(first, same_metadata);
  assert_ne!(first, history_receipt_metadata("smart", "model-a", "chat", 15, 15).unwrap());
  assert_ne!(first, history_receipt_metadata("smart", "model-b", "chat", 14, 15).unwrap());
  let value: serde_json::Value = serde_json::from_slice(&first).unwrap();
  assert_eq!(value[0], "history.entry.create.v1");
  assert_eq!(value[1], "smart");
  assert_eq!(value[2], "model-a");
  assert_eq!(value[3], "chat");
  assert_eq!(value[4], 14);
  assert_eq!(value[5], 15);
 }

 #[test]
 fn history_ipc_validation_rejects_oversized_content_before_receipt_work() {
  assert!(validate_history_values("", "output", "smart", "model-a", "chat").is_err());
  assert!(validate_history_values(&"p".repeat(MAX_PROMPT + 1), "output", "smart", "model-a", "chat").is_err());
  assert!(validate_history_values("prompt", &"o".repeat(MAX_OUTPUT + 1), "smart", "model-a", "chat").is_err());
  assert!(validate_history_values("prompt", "output", &"m".repeat(33), "model-a", "chat").is_err());
 }

 #[test]
 fn missing_history_key_policy_preserves_existing_encrypted_rows() {
  assert!(missing_history_key_error(false, false, false).is_none());
  assert!(missing_history_key_error(false, true, false).is_none());
  assert!(missing_history_key_error(true, false, false).is_none()); // legacy plaintext can be migrated
  assert!(missing_history_key_error(true, false, true).unwrap().contains("no replacement key was created"));
  assert!(missing_history_key_error(true, true, false).unwrap().contains("no replacement key was created"));

  let c = db();
  assert!(!history_has_rows(&c).unwrap());
  assert!(!history_key_was_initialized(&c).unwrap());
  c.execute(
   "INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('legacy','plain','smart','m','chat',1)",
   [],
  ).unwrap();
  assert!(history_has_rows(&c).unwrap());
  mark_history_key_initialized(&c).unwrap();
  assert!(history_key_was_initialized(&c).unwrap());
 }

 #[test]
 fn encrypted_history_presence_detects_v1_v2_v3_and_mixed_rows() {
  let c = db();
  assert!(!history_has_encrypted_rows(&c).unwrap());
  c.execute(
   "INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('legacy plain','legacy output','smart','m','chat',1)",
   [],
  ).unwrap();
  assert!(!history_has_encrypted_rows(&c).unwrap());
  c.execute(
   "UPDATE task_history SET prompt=?1 WHERE id=1",
   params![format!("{ENC_V2}encrypted")],
  ).unwrap();
  assert!(history_has_encrypted_rows(&c).unwrap());
  c.execute(
   "UPDATE task_history SET prompt='plain again', output=?1 WHERE id=1",
   params![format!("{ENC_V3}encrypted")],
  ).unwrap();
  assert!(history_has_encrypted_rows(&c).unwrap());
  c.execute(
   "UPDATE task_history SET output='legacy plain' WHERE id=1",
   [],
  ).unwrap();
  assert!(!history_has_encrypted_rows(&c).unwrap());
  c.execute(
   "UPDATE task_history SET prompt=?1 WHERE id=1",
   params![format!("{ENCRYPTED_PREFIX}encrypted")],
  ).unwrap();
  assert!(history_has_encrypted_rows(&c).unwrap());
 }

 #[test] fn encrypted_history_round_trips_and_detects_tampering() {
  let key=test_key();let meta=metadata("smart","model-a","chat",1);
  let encrypted=encrypt_text(&key,"private prompt",1,"prompt",&meta).unwrap();
  assert!(encrypted.starts_with(ENC_V3));
  assert_eq!(decrypt_text(&key,&encrypted,1,"prompt",&meta).unwrap(),"private prompt");
  let tampered=format!("{}A",encrypted);
  assert!(decrypt_text(&key,&tampered,1,"prompt",&meta).is_err());
 }

 #[test] fn ciphertext_cannot_be_moved_between_rows_or_columns() {
  let key=test_key();let meta=metadata("smart","model-a","chat",1);
  let encrypted=encrypt_text(&key,"secret",1,"prompt",&meta).unwrap();
  assert_eq!(decrypt_text(&key,&encrypted,1,"prompt",&meta).unwrap(),"secret");
  assert!(decrypt_text(&key,&encrypted,2,"prompt",&meta).is_err());
  assert!(decrypt_text(&key,&encrypted,1,"output",&meta).is_err());
 }

 #[test] fn history_metadata_is_authenticated_with_prompt_and_output() {
  let mut c=db();c.execute("UPDATE history_settings SET value='true'",[]).unwrap();
  let key=test_key();
  let id=save_secure(&mut c,&key,"private prompt","private output","smart","model-a","chat",10).unwrap();
  c.execute("UPDATE task_history SET model='model-b' WHERE id=?1",params![id]).unwrap();
  let entries=list_secure(&c,&key).unwrap();
  let entry=entries.iter().find(|entry|entry.id==id).unwrap();
  assert!(entry.prompt.starts_with("[unreadable entry:"));
  assert!(entry.output.starts_with("[unreadable entry:"));
 }

 #[test] fn one_bad_row_does_not_break_the_history_list() {
  let mut c=db();c.execute("UPDATE history_settings SET value='true'",[]).unwrap();
  let key=test_key();
  c.execute("INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('garbage','garbage','smart','m','chat',1)",[]).unwrap();
  save_secure(&mut c,&key,"good prompt","good output","smart","m","chat",2).unwrap();
  let entries=list_secure(&c,&key).unwrap();
  assert_eq!(entries.len(),2);
  assert!(entries.iter().any(|entry|entry.prompt.starts_with("[unreadable entry:")));
  assert!(entries.iter().any(|entry|entry.prompt=="good prompt"));
 }

 #[test] fn plaintext_history_rows_are_migrated_to_metadata_bound_v3() {
  let db=db();
  db.execute("INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('old prompt','old output','smart','m','chat',1)",[]).unwrap();
  let key=test_key();migrate_plaintext_rows(&db,&key).unwrap();
  let (p,o):(String,String)=db.query_row("SELECT prompt,output FROM task_history WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
  assert!(p.starts_with(ENC_V3));assert!(o.starts_with(ENC_V3));
  let meta=metadata("smart","m","chat",1);
  assert_eq!(decrypt_text(&key,&p,1,"prompt",&meta).unwrap(),"old prompt");
  assert_eq!(decrypt_text(&key,&o,1,"output",&meta).unwrap(),"old output");
 }

 #[test] fn legacy_v2_rows_migrate_without_losing_existing_ciphertext() {
  let db=db();let key=test_key();let meta=metadata("smart","m","chat",42);
  let prompt=encrypt_legacy_v2(&key,"legacy prompt",1,"prompt");
  let output=encrypt_legacy_v2(&key,"legacy output",1,"output");
  db.execute(
   "INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES(?1,?2,'smart','m','chat',42)",
   params![prompt,output]
  ).unwrap();
  migrate_plaintext_rows(&db,&key).unwrap();
  let (p,o):(String,String)=db.query_row("SELECT prompt,output FROM task_history WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
  assert!(p.starts_with(ENC_V3));assert!(o.starts_with(ENC_V3));
  assert_eq!(decrypt_text(&key,&p,1,"prompt",&meta).unwrap(),"legacy prompt");
  assert_eq!(decrypt_text(&key,&o,1,"output",&meta).unwrap(),"legacy output");
 }

 #[test] fn legacy_v1_rows_migrate_without_losing_existing_ciphertext() {
  let db=db();let key=test_key();let meta=metadata("smart","m","chat",43);
  let prompt=encrypt_legacy_v1(&key,"legacy v1 prompt");
  let output=encrypt_legacy_v1(&key,"legacy v1 output");
  db.execute(
   "INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES(?1,?2,'smart','m','chat',43)",
   params![prompt,output]
  ).unwrap();
  migrate_plaintext_rows(&db,&key).unwrap();
  let (p,o):(String,String)=db.query_row("SELECT prompt,output FROM task_history WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
  assert!(p.starts_with(ENC_V3));assert!(o.starts_with(ENC_V3));
  assert_eq!(decrypt_text(&key,&p,1,"prompt",&meta).unwrap(),"legacy v1 prompt");
  assert_eq!(decrypt_text(&key,&o,1,"output",&meta).unwrap(),"legacy v1 output");
 }

 #[test] fn corrupt_v1_row_does_not_block_good_history_migration() {
  let db=db();
  db.execute("INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('ujani:v1:%%%','ujani:v1:%%%','smart','m','chat',1)",[]).unwrap();
  db.execute("INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('good prompt','good output','smart','m','chat',2)",[]).unwrap();
  let key=test_key();migrate_plaintext_rows(&db,&key).unwrap();
  let (bad_prompt,bad_output):(String,String)=db.query_row("SELECT prompt,output FROM task_history WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
  assert_eq!(bad_prompt,"ujani:v1:%%%");assert_eq!(bad_output,"ujani:v1:%%%");
  let (good_prompt,good_output):(String,String)=db.query_row("SELECT prompt,output FROM task_history WHERE id=2",[],|r|Ok((r.get(0)?,r.get(1)?))).unwrap();
  assert!(good_prompt.starts_with(ENC_V3));assert!(good_output.starts_with(ENC_V3));
  let entries=list_secure(&db,&key).unwrap();
  assert_eq!(entries.len(),2);
  assert!(entries.iter().any(|entry|entry.prompt.starts_with("[unreadable entry:")));
  assert!(entries.iter().any(|entry|entry.prompt=="good prompt"));
 }

 #[test] fn corrupt_ciphertext_does_not_leave_plaintext_sibling_at_rest() {
  let db=db();
  db.execute(
   "INSERT INTO task_history(prompt,output,mode,model,kind,created_at) VALUES('ujani:v1:%%%','still private plaintext','smart','m','chat',7)",
   [],
  ).unwrap();
  let key=test_key();
  migrate_plaintext_rows(&db,&key).unwrap();
  let (prompt,output):(String,String)=db.query_row(
   "SELECT prompt,output FROM task_history WHERE id=1",[],|r|Ok((r.get(0)?,r.get(1)?))
  ).unwrap();
  assert_eq!(prompt,"ujani:v1:%%%");
  assert!(output.starts_with(ENC_V3));
  let meta=metadata("smart","m","chat",7);
  assert_eq!(decrypt_text(&key,&output,1,"output",&meta).unwrap(),"still private plaintext");
 }

 #[test] fn disabled_by_default(){let mut c=db();assert!(!is_enabled(&c).unwrap());assert!(save(&mut c,"p","o","smart","m","chat",1).is_err());}
 #[test] fn disabled_history_does_not_require_a_credential_key(){let c=db();assert!(!is_enabled(&c).unwrap());assert!(list(&c).unwrap().is_empty());}
 #[test] fn saves_lists_and_deletes(){let mut c=db();c.execute("UPDATE history_settings SET value='true'",[]).unwrap();let id=save(&mut c,"p","o","smart","m","chat",100).unwrap();assert_eq!(list(&c).unwrap().len(),1);c.execute("DELETE FROM task_history WHERE id=?1",params![id]).unwrap();assert!(list(&c).unwrap().is_empty());}
 #[test] fn enforces_retention_and_limit(){let mut c=db();c.execute("UPDATE history_settings SET value='true'",[]).unwrap();save(&mut c,"old","o","smart","m","chat",1).unwrap();let t=RETENTION_SECONDS+100;for n in 0..(MAX_ENTRIES+2){save(&mut c,&format!("p{n}"),"o","smart","m","chat",t+n).unwrap();}let rows=list(&c).unwrap();assert_eq!(rows.len() as i64,MAX_ENTRIES);assert!(rows.iter().all(|r|r.prompt!="old"));}
 #[test] fn stored_results_are_bounded(){let mut c=db();c.execute("UPDATE history_settings SET value='true'",[]).unwrap();let large="x".repeat(MAX_STORED_OUTPUT+100);save(&mut c,"p",&large,"smart","m","chat",1).unwrap();let row=list(&c).unwrap().remove(0);assert!(row.output.len()<=MAX_STORED_OUTPUT+64);assert!(row.output.contains("truncated to 64 KiB"));}
 #[test] fn rejects_oversized_values(){let mut c=db();c.execute("UPDATE history_settings SET value='true'",[]).unwrap();assert!(save(&mut c,&"p".repeat(MAX_PROMPT+1),"o","smart","m","chat",1).is_err());assert!(save(&mut c,"p",&"o".repeat(MAX_OUTPUT+1),"smart","m","chat",1).is_err());}

 #[test]
 fn every_v3_authenticated_metadata_field_is_bound_to_history_ciphertext() {
  let key = test_key();
  let original = metadata("smart", "model-a", "chat", 42);
  let encrypted = encrypt_text(&key, "private history", 7, "prompt", &original).unwrap();
  assert_eq!(
   decrypt_text(&key, &encrypted, 7, "prompt", &original).unwrap(),
   "private history"
  );

  let changed_mode = metadata("worker", "model-a", "chat", 42);
  let changed_model = metadata("smart", "model-b", "chat", 42);
  let changed_kind = metadata("smart", "model-a", "completion", 42);
  let changed_timestamp = metadata("smart", "model-a", "chat", 43);

  for altered in [changed_mode, changed_model, changed_kind, changed_timestamp] {
   assert!(
    decrypt_text(&key, &encrypted, 7, "prompt", &altered).is_err(),
    "modified row metadata must invalidate authenticated ciphertext"
   );
  }
  assert!(
   decrypt_text(&key, &encrypted, 8, "prompt", &original).is_err(),
   "modified row identifier must invalidate authenticated ciphertext"
  );
  assert!(
   decrypt_text(&key, &encrypted, 7, "output", &original).is_err(),
   "modified column identifier must invalidate authenticated ciphertext"
  );
 }

 #[test]
 fn secure_history_save_rolls_back_placeholder_when_encryption_update_fails() {
  let mut c = db();
  c.execute("UPDATE history_settings SET value='true'", []).unwrap();
  c.execute_batch(
   "CREATE TRIGGER reject_history_ciphertext_update
    BEFORE UPDATE OF prompt, output ON task_history
    BEGIN
      SELECT RAISE(ABORT, 'injected encryption persistence failure');
    END;"
  ).unwrap();

  let key = test_key();
  assert!(save_secure(
   &mut c, &key, "private prompt", "private output", "smart", "model-a", "chat", 10
  ).is_err());

  let rows: i64 = c.query_row("SELECT COUNT(*) FROM task_history", [], |row| row.get(0)).unwrap();
  assert_eq!(rows, 0, "failed encryption must not leave an empty or plaintext placeholder row");
 }

}

#[cfg(test)]
mod history_receipt_metadata_privacy_tests {
    use super::history_receipt_metadata;

    #[test]
    fn history_receipt_metadata_contains_only_bounded_non_content_fields() {
        let prompt = "private prompt that must never enter receipt metadata";
        let output = "private model output that must never enter receipt metadata";
        let encoded = history_receipt_metadata(
            "smart",
            "model-a",
            "chat",
            prompt.len(),
            output.len(),
        )
        .expect("bounded history receipt metadata should encode");

        let value: serde_json::Value =
            serde_json::from_slice(&encoded).expect("receipt metadata should be valid JSON");
        assert_eq!(
            value,
            serde_json::json!([
                "history.entry.create.v1",
                "smart",
                "model-a",
                "chat",
                prompt.len(),
                output.len()
            ])
        );

        let serialized = String::from_utf8(encoded).expect("JSON metadata is UTF-8");
        assert!(!serialized.contains(prompt));
        assert!(!serialized.contains(output));
    }
}


#[cfg(test)]
mod history_command_boundary_tests {
    const SOURCE: &str = include_str!("history.rs");

    fn command_body(signature: &str) -> &'static str {
        let start = SOURCE.find(signature).expect("command signature must exist");
        let tail = &SOURCE[start..];
        let end = tail
            .find("\n#[tauri::command]")
            .unwrap_or(tail.len());
        &tail[..end]
    }

    fn assert_ordered(command: &str, markers: &[&str]) {
        let mut previous = 0;
        for marker in markers {
            let offset = command[previous..]
                .find(marker)
                .unwrap_or_else(|| panic!("expected {marker:?} after byte {previous}"));
            previous += offset + marker.len();
        }
    }

    #[test]
    fn history_enable_requires_native_consent_before_receipt_or_storage_mutation() {
        let command = command_body("pub async fn set_task_history_enabled(");
        assert_ordered(command, &[
            "confirm_native(",
            "with_local_state_receipt(",
            "let db = open(&app)?;",
            "migrate_plaintext_rows(&db, &key)?;",
            "UPDATE history_settings SET value=?1",
        ]);
        assert!(command.contains("skip_disabled_history_write"));
        assert!(command.contains("No history settings were changed"));
    }

    #[test]
    fn history_save_rejects_invalid_or_disabled_requests_before_receipt_reservation() {
        let command = command_body("pub fn save_task_history(");
        assert_ordered(command, &[
            "validate_history_values(",
            "settings_read_only(&app)?",
            "require_history_enabled(&current_settings)?",
            "with_local_state_receipt(",
            "let mut db = open(&app)?;",
            "save_secure(",
        ]);
    }

    #[test]
    fn destructive_history_commands_require_native_consent_then_receipt_before_delete() {
        for (signature, delete_statement) in [
            ("pub async fn delete_task_history(", "DELETE FROM task_history WHERE id=?1"),
            ("pub async fn clear_task_history(", "DELETE FROM task_history"),
        ] {
            let command = command_body(signature);
            assert_ordered(command, &[
                "confirm_native(",
                "with_local_state_receipt(",
                "let db = open(&app)?;",
                delete_statement,
            ]);
            assert!(command.contains("No data was changed"));
        }
    }
    #[test]
    fn encrypted_history_v3_rejects_tampered_row_identity_and_plaintext_metadata() {
        let key = crate::os_random_bytes::<32>().expect("OS CSPRNG should be available in tests");
        let metadata = super::HistoryMetadata {
            mode: "smart",
            model: "llama3.2",
            kind: "chat",
            created_at: 1_765_000_000,
        };
        let encrypted = super::encrypt_text(&key, "private history", 42, "prompt", &metadata)
            .expect("history value should encrypt");

        assert_eq!(
            super::decrypt_text(&key, &encrypted, 42, "prompt", &metadata).unwrap(),
            "private history"
        );

        let tampered_metadata = [
            super::HistoryMetadata { mode: "fortress", ..metadata },
            super::HistoryMetadata { model: "different-model", ..metadata },
            super::HistoryMetadata { kind: "translation", ..metadata },
            super::HistoryMetadata { created_at: metadata.created_at + 1, ..metadata },
        ];
        for changed in tampered_metadata {
            assert!(
                super::decrypt_text(&key, &encrypted, 42, "prompt", &changed).is_err(),
                "changing authenticated row metadata must invalidate the ciphertext"
            );
        }

        assert!(
            super::decrypt_text(&key, &encrypted, 43, "prompt", &metadata).is_err(),
            "moving ciphertext to another row must fail authentication"
        );
        assert!(
            super::decrypt_text(&key, &encrypted, 42, "output", &metadata).is_err(),
            "moving ciphertext between prompt/output columns must fail authentication"
        );
    }

}
