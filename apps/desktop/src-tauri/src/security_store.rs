//! Durable security state for provenance receipts, peer replay protection and cloud budgets.
//! This module stores metadata only; it never stores prompts, outputs, API keys or peer private keys.
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, Transaction, TransactionBehavior};
use serde::{Deserialize, Serialize};
use ed25519_dalek::VerifyingKey;
use std::{fs, io::{BufRead, BufReader, Write}, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Manager};
use crate::native_consent::confirm_native;
use std::collections::HashSet;
use ujani_core::peer_protocol::{ReplayGuard, SignedTaskEnvelope};
use ujani_core::self_evolution_approval::VerifiedSelfEvolutionApproval;
use ujani_core::self_evolution_approval_replay::{
    consume_verified_self_evolution_approval, ApprovalConsumptionError,
    ApprovalNonceStoreError, SelfEvolutionApprovalNonceStore,
};
use ujani_core::registered_operations;
use ujani_core::{sha256_hex, validate_receipt, ExecutionOutcome, ExecutionReceipt, NetworkActivity, ReceiptExecutionLocation};

const MAX_RECEIPTS: i64 = 10_000;
const MAX_RECEIPT_JSON_BYTES: usize = 16 * 1024;
const MAX_ARCHIVE_RECEIPT_LINE_BYTES: usize = MAX_RECEIPT_JSON_BYTES + 512;
const MAX_ARCHIVE_FILE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_ARCHIVE_RECEIPTS_PER_FILE: i64 =
    (MAX_ARCHIVE_FILE_BYTES as usize / MAX_ARCHIVE_RECEIPT_LINE_BYTES) as i64;
const KEEP_AFTER_ARCHIVE: i64 = 5_000;
const ARCHIVE_TRIGGER: i64 = MAX_RECEIPTS - 100;
const RECEIPT_SLOT_TTL_SECONDS: u64 = 900;
const MAX_REPLAY_ENTRIES: i64 = 4_096;
const MAX_NONCE_TTL_SECONDS: u64 = 300;
const MIN_DAILY_CLOUD_TOKEN_LIMIT: i64 = 10_000;
const MAX_DAILY_CLOUD_TOKEN_LIMIT: i64 = 5_000_000;
const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// Verification summary for the local hash-chained execution receipt ledger.
/// Integrity summary for the local append-only execution receipt ledger.
#[derive(Debug, Clone, Serialize)]
pub struct ReceiptLedgerStatus {
    pub entries: i64,
    pub valid: bool,
    pub head_sha256: String,
}

/// Metadata-only execution receipt shown in the local privacy/provenance panel.
/// One verified receipt and its ledger-chain record hash.
#[derive(Debug, Clone, Serialize)]
pub struct ReceiptLedgerEntry {
    pub receipt: ExecutionReceipt,
    pub record_hash: String,
}

/// Current per-installation BYOK token reservation for the UTC day.
/// Per-installation UTC-day cloud token usage and remaining allowance.
#[derive(Debug, Clone, Serialize)]
pub struct CloudBudgetStatus {
    pub utc_day: i64,
    pub reserved_tokens: i64,
    pub daily_limit_tokens: i64,
    pub remaining_tokens: i64,
}

fn now_seconds() -> Result<u64, String> {
    SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs()).map_err(|e| format!("System clock is before Unix epoch: {e}"))
}

fn open(app: &AppHandle) -> Result<Connection, String> {
    let mut dir: PathBuf = app.path().app_data_dir()
        .map_err(|e| format!("Could not locate UJANI app data directory: {e}"))?;
    fs::create_dir_all(&dir).map_err(|e| format!("Could not create UJANI app data directory: {e}"))?;
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("Could not secure UJANI app data directory: {e}"))?;
    }
    dir.push("security-state.sqlite3");
    let db = Connection::open(&dir).map_err(|e| format!("Could not open UJANI security store: {e}"))?;
    #[cfg(unix)] {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o600))
            .map_err(|e| format!("Could not secure UJANI security database: {e}"))?;
    }
    db.busy_timeout(std::time::Duration::from_secs(3)).map_err(|e| e.to_string())?;
    initialize(&db)?;
    Ok(db)
}

/// Open an already-existing security database without creating directories,
/// creating a database, applying schema migrations, or changing SQLite state.
fn open_existing_read_only_at_path(path: &Path) -> Result<Option<Connection>, String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("Could not inspect existing UJANI security store: {error}")),
    };
    if metadata.file_type().is_symlink() || !metadata.is_file() {
        return Err("Existing UJANI security store is not a regular file.".into());
    }
    // SQLite's NOFOLLOW protection applies to path resolution as well as the
    // final database component on some platform VFS implementations. macOS
    // commonly exposes temporary/app-data paths through aliases such as /var
    // -> /private/var. Resolve the parent directory only, then retain the
    // final-component symlink check and SQLITE_OPEN_NOFOLLOW protection.
    // This also makes the path passed to SQLite stable with respect to benign
    // parent-directory aliases without following a database-file symlink.
    let parent = path.parent()
        .ok_or_else(|| "UJANI security database path has no parent directory.".to_string())?;
    let file_name = path.file_name()
        .ok_or_else(|| "UJANI security database path has no filename.".to_string())?;
    let canonical_parent = fs::canonicalize(parent)
        .map_err(|error| format!("Could not resolve UJANI security store directory: {error}"))?;
    let canonical_path = canonical_parent.join(file_name);
    let canonical_metadata = fs::symlink_metadata(&canonical_path)
        .map_err(|error| format!("Could not re-inspect existing UJANI security store: {error}"))?;
    if canonical_metadata.file_type().is_symlink() || !canonical_metadata.is_file() {
        return Err("Existing UJANI security store is not a regular file.".into());
    }

    // NOFOLLOW rejects a symlink swapped into the final path component between
    // the metadata check and sqlite3_open_v2. Parent aliases are resolved above.
    let db = Connection::open_with_flags(
        &canonical_path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NOFOLLOW,
    )
    .map_err(|error| format!("Could not read existing UJANI security store: {error}"))?;
    db.busy_timeout(std::time::Duration::from_secs(3))
        .map_err(|error| error.to_string())?;
    Ok(Some(db))
}

fn open_existing_read_only(app: &AppHandle) -> Result<Option<Connection>, String> {
    let mut path = app.path().app_data_dir()
        .map_err(|error| format!("Could not locate UJANI app data directory: {error}"))?;
    path.push("security-state.sqlite3");
    open_existing_read_only_at_path(&path)
}

fn empty_receipt_ledger_status(archive_dir: &Path) -> Result<ReceiptLedgerStatus, String> {
    match fs::symlink_metadata(archive_dir) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect receipt archive directory: {error}")),
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err("Receipt archive path is not a regular directory.".into());
        }
        Ok(_) => {
            let mut entries = fs::read_dir(archive_dir)
                .map_err(|error| format!("Could not inspect receipt archive directory: {error}"))?;
            if entries.next().transpose()
                .map_err(|error| format!("Could not inspect receipt archive contents: {error}"))?
                .is_some()
            {
                return Err("Receipt archive data exists without its security database index; ledger integrity cannot be established.".into());
            }
        }
    }

    Ok(ReceiptLedgerStatus {
        entries: 0,
        valid: true,
        head_sha256: GENESIS_HASH.to_string(),
    })
}

fn cloud_budget_status_from_db(
    db: Option<&Connection>,
    utc_day: i64,
) -> Result<CloudBudgetStatus, String> {
    let (reserved_tokens, daily_limit_tokens) = match db {
        None => (0, 250_000),
        Some(db) => {
            let used: i64 = db.query_row(
                "SELECT reserved_tokens FROM cloud_budget WHERE utc_day=?1",
                params![utc_day],
                |row| row.get(0),
            ).optional().map_err(|error| error.to_string())?.unwrap_or(0);
            let limit: i64 = db.query_row(
                "SELECT daily_limit_tokens FROM cloud_budget_settings WHERE id=1",
                [],
                |row| row.get(0),
            ).map_err(|error| error.to_string())?;
            (used, limit)
        }
    };
    Ok(CloudBudgetStatus {
        utc_day,
        reserved_tokens,
        daily_limit_tokens,
        remaining_tokens: daily_limit_tokens.saturating_sub(reserved_tokens),
    })
}

fn with_immediate_state_transaction<T, F>(
    db: &mut Connection,
    execute: F,
) -> Result<T, String>
where
    F: FnOnce(&Transaction<'_>) -> Result<T, String>,
{
    let transaction = db
        .transaction_with_behavior(TransactionBehavior::Immediate)
        .map_err(|error| format!("Could not acquire local state mutation lock: {error}"))?;
    let value = execute(&transaction)?;
    transaction
        .commit()
        .map_err(|error| format!("Could not commit local state mutation lock: {error}"))?;
    Ok(value)
}

/// Serialize short local-state mutations across processes using SQLite's immediate writer lock.
/// The callback must not open another write transaction on this database.
pub(crate) fn with_local_state_lock<T, F>(app: &AppHandle, execute: F) -> Result<T, String>
where
    F: FnOnce() -> Result<T, String>,
{
    let mut db = open(app)?;
    with_immediate_state_transaction(&mut db, |_| execute())
}

fn initialize(db: &Connection) -> Result<(), String> {
    db.execute_batch(
        "PRAGMA foreign_keys=ON;
         PRAGMA secure_delete=ON;
         PRAGMA journal_mode=DELETE;
         CREATE TABLE IF NOT EXISTS execution_receipts(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           task_id TEXT NOT NULL,
           receipt_json TEXT NOT NULL,
           previous_hash TEXT NOT NULL,
           record_hash TEXT NOT NULL
         );
         CREATE INDEX IF NOT EXISTS idx_receipts_task ON execution_receipts(task_id);
         CREATE TABLE IF NOT EXISTS receipt_checkpoint(
           id INTEGER PRIMARY KEY CHECK(id = 1),
           head_hash TEXT NOT NULL,
           archived_entries INTEGER NOT NULL,
           archived_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS receipt_archive_index(
           id INTEGER PRIMARY KEY AUTOINCREMENT,
           archive_file TEXT NOT NULL,
           previous_hash TEXT NOT NULL,
           head_hash TEXT NOT NULL,
           entries INTEGER NOT NULL,
           archived_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS receipt_slots(
           task_id TEXT PRIMARY KEY,
           reserved_at INTEGER NOT NULL
         );
         CREATE TABLE IF NOT EXISTS peer_replay_nonces(
           peer_id TEXT NOT NULL,
           nonce TEXT NOT NULL,
           expires_at INTEGER NOT NULL,
           PRIMARY KEY(peer_id, nonce)
         );
         CREATE INDEX IF NOT EXISTS idx_peer_nonce_expiry ON peer_replay_nonces(expires_at);
         CREATE TABLE IF NOT EXISTS cloud_budget(
           utc_day INTEGER PRIMARY KEY,
           reserved_tokens INTEGER NOT NULL CHECK(reserved_tokens >= 0)
         );
         CREATE TABLE IF NOT EXISTS cloud_budget_settings(
           id INTEGER PRIMARY KEY CHECK(id=1),
           daily_limit_tokens INTEGER NOT NULL CHECK(daily_limit_tokens BETWEEN 10000 AND 5000000)
         );
         INSERT OR IGNORE INTO cloud_budget_settings(id,daily_limit_tokens) VALUES(1,250000);
         CREATE TABLE IF NOT EXISTS trusted_peers(
           peer_id TEXT PRIMARY KEY,
           public_key_hex TEXT NOT NULL,
           label TEXT NOT NULL,
           enrolled_at INTEGER NOT NULL,
           revoked_at INTEGER
         );
         CREATE TABLE IF NOT EXISTS self_evolution_approval_nonces(
           approver_id TEXT NOT NULL,
           nonce BLOB NOT NULL CHECK(length(nonce)=16),
           expires_at_unix_ms INTEGER NOT NULL CHECK(expires_at_unix_ms > 0),
           consumed_at_unix_ms INTEGER NOT NULL CHECK(consumed_at_unix_ms > 0),
           PRIMARY KEY(approver_id, nonce)
         );
         CREATE INDEX IF NOT EXISTS idx_self_evolution_approval_expiry
           ON self_evolution_approval_nonces(expires_at_unix_ms);"
    ).map_err(|e| format!("Could not initialise UJANI security store: {e}"))
}

/// SQLite-backed single-use approval nonce store. Claims are metadata only;
/// proposal contents, prompts and model output are never persisted here.
struct SqliteSelfEvolutionApprovalNonceStore {
    db: Connection,
}

impl SqliteSelfEvolutionApprovalNonceStore {
    /// The clock is sampled only after the IMMEDIATE transaction has acquired
    /// its write lock. Tests inject a clock to verify this ordering deterministically.
    fn claim_nonce_with_clock(
        &mut self,
        approver_id: &str,
        nonce: &[u8; 16],
        expires_at_unix_ms: u64,
        now_unix_ms: impl FnOnce() -> Result<u64, ApprovalNonceStoreError>,
    ) -> Result<(), ApprovalNonceStoreError> {
        if approver_id.is_empty()
            || approver_id.len() > 128
            || !approver_id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._:-".contains(&byte))
            || nonce.iter().all(|byte| *byte == 0)
        {
            return Err(ApprovalNonceStoreError::InvalidRecord);
        }

        let expires_at = i64::try_from(expires_at_unix_ms)
            .map_err(|_| ApprovalNonceStoreError::InvalidRecord)?;
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(|_| ApprovalNonceStoreError::StorageUnavailable)?;

        let now_unix_ms = now_unix_ms()?;
        if expires_at_unix_ms <= now_unix_ms {
            return Err(ApprovalNonceStoreError::Expired);
        }
        let now = i64::try_from(now_unix_ms)
            .map_err(|_| ApprovalNonceStoreError::StorageUnavailable)?;

        // Expired receipts cannot authorize any future operation and may be
        // compacted only after the fresh, post-lock expiry decision.
        tx.execute(
            "DELETE FROM self_evolution_approval_nonces WHERE expires_at_unix_ms <= ?1",
            params![now],
        )
        .map_err(|_| ApprovalNonceStoreError::StorageUnavailable)?;

        let inserted = tx
            .execute(
                "INSERT INTO self_evolution_approval_nonces
                 (approver_id, nonce, expires_at_unix_ms, consumed_at_unix_ms)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(approver_id, nonce) DO NOTHING",
                params![approver_id, nonce.as_slice(), expires_at, now],
            )
            .map_err(|_| ApprovalNonceStoreError::StorageUnavailable)?;
        if inserted != 1 {
            return Err(ApprovalNonceStoreError::AlreadyConsumed);
        }

        tx.commit()
            .map_err(|_| ApprovalNonceStoreError::StorageUnavailable)
    }
}

impl SelfEvolutionApprovalNonceStore for SqliteSelfEvolutionApprovalNonceStore {
    fn claim_nonce(
        &mut self,
        approver_id: &str,
        nonce: &[u8; 16],
        expires_at_unix_ms: u64,
    ) -> Result<(), ApprovalNonceStoreError> {
        self.claim_nonce_with_clock(approver_id, nonce, expires_at_unix_ms, || {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|_| ApprovalNonceStoreError::StorageUnavailable)?
                .as_millis();
            u64::try_from(now).map_err(|_| ApprovalNonceStoreError::StorageUnavailable)
        })
    }
}


pub(crate) fn consume_self_evolution_approval(
    app: &AppHandle,
    approval: &VerifiedSelfEvolutionApproval,
) -> Result<(), ApprovalConsumptionError> {
    let db = open(app).map_err(|_| {
        ApprovalConsumptionError::Store(ApprovalNonceStoreError::StorageUnavailable)
    })?;
    let mut store = SqliteSelfEvolutionApprovalNonceStore { db };
    consume_verified_self_evolution_approval(approval, &mut store)
}

/// Append one validated receipt in an immediate transaction. A retry with the
/// same task ID and identical receipt is idempotent; conflicting task data is rejected.
fn append_receipt_db(db: &mut Connection, receipt: &ExecutionReceipt, require_reserved_slot: bool) -> Result<String, String> {
    validate_receipt(receipt).map_err(|e| format!("Execution receipt rejected: {e:?}"))?;
    let receipt_json = serde_json::to_string(receipt)
        .map_err(|e| format!("Could not encode execution receipt: {e}"))?;
    if receipt_json.len() > MAX_RECEIPT_JSON_BYTES {
        return Err("Execution receipt exceeds the 16 KiB storage limit.".into());
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    let owns_slot: i64 = tx.query_row(
        "SELECT COUNT(*) FROM receipt_slots WHERE task_id=?1",
        params![receipt.task_id],
        |r| r.get(0),
    ).map_err(|e| e.to_string())?;
    if require_reserved_slot && owns_slot == 0 {
        return Err("Updater receipt requires its original live reservation.".into());
    }
    if require_reserved_slot {
        let reserved_at: i64 = tx.query_row(
            "SELECT reserved_at FROM receipt_slots WHERE task_id=?1",
            params![receipt.task_id],
            |r| r.get(0),
        ).map_err(|e| format!("Updater receipt reservation is unavailable: {e}"))?;
        let now = now_seconds()?;
        if !reservation_is_live(reserved_at, now) {
            return Err("Updater receipt reservation expired; installation outcome cannot be attached safely.".into());
        }
    }
    let existing: Option<(String, String)> = tx.query_row(
        "SELECT receipt_json,record_hash FROM execution_receipts WHERE task_id=?1 ORDER BY id DESC LIMIT 1",
        params![receipt.task_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    ).optional().map_err(|e| e.to_string())?;
    if let Some((existing_json, existing_hash)) = existing {
        if existing_json != receipt_json {
            return Err("A different provenance receipt already exists for this task identifier.".into());
        }
        tx.execute("DELETE FROM receipt_slots WHERE task_id=?1", params![receipt.task_id])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        return Ok(existing_hash);
    }
    let count: i64 = tx.query_row("SELECT COUNT(*) FROM execution_receipts", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let reserved: i64 = tx.query_row("SELECT COUNT(*) FROM receipt_slots", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count >= MAX_RECEIPTS || (owns_slot == 0 && count.saturating_add(reserved) >= MAX_RECEIPTS) {
        return Err("Execution receipt ledger is full or has no reserved capacity; archive support is required before accepting more receipts.".into());
    }
    let previous: Option<String> = tx.query_row(
        "SELECT record_hash FROM execution_receipts ORDER BY id DESC LIMIT 1", [], |r| r.get(0)
    ).optional().map_err(|e| e.to_string())?;
    let checkpoint: Option<String> = tx.query_row(
        "SELECT head_hash FROM receipt_checkpoint WHERE id=1", [], |r| r.get(0)
    ).optional().map_err(|e| e.to_string())?;
    let previous_hash = previous.or(checkpoint).unwrap_or_else(|| GENESIS_HASH.to_string());
    let record_hash = sha256_hex(format!("{previous_hash}:{receipt_json}").as_bytes());
    tx.execute(
        "INSERT INTO execution_receipts(task_id,receipt_json,previous_hash,record_hash) VALUES(?1,?2,?3,?4)",
        params![receipt.task_id, receipt_json, previous_hash, record_hash]
    ).map_err(|e| format!("Could not append execution receipt: {e}"))?;
    tx.execute("DELETE FROM receipt_slots WHERE task_id=?1", params![receipt.task_id])
        .map_err(|e| format!("Could not consume execution receipt reservation: {e}"))?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(record_hash)
}

#[derive(Deserialize)]
/// One receipt record reconstructed from an immutable JSONL archive line.
struct ArchivedReceipt {
    previous_hash: String,
    record_hash: String,
    receipt: ExecutionReceipt,
}

/// Verify indexed archive files in order, including every receipt hash and checkpoint link.
/// Read one JSONL record without allowing an attacker-controlled line to allocate
/// beyond the configured receipt-line limit. Unlike BufRead::lines(), this checks
/// the next chunk before extending the output buffer.
fn read_bounded_archive_line(reader: &mut impl BufRead) -> std::io::Result<Option<Vec<u8>>> {
    let mut line = Vec::with_capacity(MAX_ARCHIVE_RECEIPT_LINE_BYTES.min(4 * 1024));
    loop {
        let available = reader.fill_buf()?;
        if available.is_empty() {
            return if line.is_empty() { Ok(None) } else { Ok(Some(line)) };
        }
        let newline = available.iter().position(|byte| *byte == b'\n');
        let chunk_len = newline.map_or(available.len(), |index| index + 1);
        if line.len().saturating_add(chunk_len) > MAX_ARCHIVE_RECEIPT_LINE_BYTES {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "receipt archive line exceeds the configured limit",
            ));
        }
        line.extend_from_slice(&available[..chunk_len]);
        reader.consume(chunk_len);
        if newline.is_some() {
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            return Ok(Some(line));
        }
    }
}

fn verify_archive_index(
    db: &Connection, archive_dir: &Path,
) -> Result<(bool, i64, String), String> {
    let mut statement = db.prepare(
        "SELECT archive_file,previous_hash,head_hash,entries FROM receipt_archive_index ORDER BY id ASC"
    ).map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok((
        row.get::<_, String>(0)?, row.get::<_, String>(1)?,
        row.get::<_, String>(2)?, row.get::<_, i64>(3)?
    ))).map_err(|e| e.to_string())?;
    let mut previous = GENESIS_HASH.to_string();
    let mut total = 0_i64;
    let mut valid = true;
    for row in rows {
        let (archive_file, expected_previous, expected_head, expected_entries) =
            row.map_err(|e| e.to_string())?;
        if expected_previous != previous
            || !archive_file.starts_with("receipts-")
            || !archive_file.ends_with(".jsonl")
            || archive_file.contains("..")
            || !archive_file.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'.')
            || Path::new(&archive_file).file_name().and_then(|name| name.to_str()) != Some(archive_file.as_str()) {
            valid = false;
            break;
        }
        let archive_path = archive_dir.join(&archive_file);
        let metadata = match fs::symlink_metadata(&archive_path) {
            Ok(metadata) => metadata, Err(_) => { valid = false; break; }
        };
        if metadata.file_type().is_symlink() || !metadata.is_file() || metadata.len() > MAX_ARCHIVE_FILE_BYTES {
            valid = false;
            break;
        }
        let file = match fs::File::open(&archive_path) {
            Ok(file) => file, Err(_) => { valid = false; break; }
        };
        let mut count = 0_i64;
        let mut reader = BufReader::new(file);
        loop {
            let line = match read_bounded_archive_line(&mut reader) {
                Ok(Some(line)) => line,
                Ok(None) => break,
                Err(_) => { valid = false; break; }
            };
            let archived: ArchivedReceipt = match serde_json::from_slice(&line) {
                Ok(row) => row, Err(_) => { valid = false; break; }
            };
            let json = serde_json::to_string(&archived.receipt)
                .map_err(|e| format!("Could not encode archived receipt: {e}"))?;
            if json.len() > MAX_RECEIPT_JSON_BYTES
                || archived.previous_hash != previous
                || validate_receipt(&archived.receipt).is_err()
                || sha256_hex(format!("{}:{json}", archived.previous_hash).as_bytes()) != archived.record_hash {
                valid = false;
                break;
            }
            previous = archived.record_hash;
            count += 1;
        }
        if !valid || count != expected_entries || previous != expected_head {
            valid = false;
            break;
        }
        total = total.saturating_add(count);
    }
    Ok((valid, total, previous))
}

/// Verify the archive checkpoint and retained chain using one consistent SQLite snapshot.
fn verify_receipts_db_with_archive(
    db: &Connection, archive_dir: Option<&Path>,
) -> Result<ReceiptLedgerStatus, String> {
    // Keep the checkpoint, archive index and retained rows in one SQLite snapshot.
    let _snapshot = db.unchecked_transaction().map_err(|e| e.to_string())?;
    let checkpoint: Option<(String, i64)> = db.query_row(
        "SELECT head_hash,archived_entries FROM receipt_checkpoint WHERE id=1", [],
        |r| Ok((r.get(0)?, r.get(1)?))
    ).optional().map_err(|e| e.to_string())?;
    let (checkpoint_head, archived_entries) =
        checkpoint.unwrap_or_else(|| (GENESIS_HASH.to_string(), 0));
    let retained_count: i64 = db.query_row(
        "SELECT COUNT(*) FROM execution_receipts", [],
        |r| r.get(0)
    ).map_err(|e| e.to_string())?;
    if archived_entries < 0 {
        return Ok(ReceiptLedgerStatus {
            entries: retained_count,
            valid: false,
            head_sha256: checkpoint_head,
        });
    }
    if retained_count > MAX_RECEIPTS {
        return Ok(ReceiptLedgerStatus {
            entries: retained_count.saturating_add(archived_entries),
            valid: false,
            head_sha256: checkpoint_head,
        });
    }
    let mut statement = db.prepare(
        "SELECT length(CAST(receipt_json AS BLOB)),receipt_json,previous_hash,record_hash FROM execution_receipts ORDER BY id ASC"
    ).map_err(|e| e.to_string())?;
    let mut rows = statement.query([]).map_err(|e| e.to_string())?;
    let (mut previous, mut valid) = (checkpoint_head.clone(), true);
    if archived_entries > 0 {
        match archive_dir {
            Some(dir) => {
                let (archive_valid, count, head) = verify_archive_index(db, dir)?;
                valid = archive_valid && count == archived_entries && head == checkpoint_head;
            }
            None => valid = false,
        }
    } else {
        let archive_count: i64 = db.query_row("SELECT COUNT(*) FROM receipt_archive_index", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        if archive_count != 0 || checkpoint_head != GENESIS_HASH { valid = false; }
    }
    let mut entries = 0_i64;
    while let Some(row) = rows.next().map_err(|e| e.to_string())? {
        // Check SQLite's byte length before copying the TEXT value into a Rust String.
        let receipt_json_bytes: i64 = row.get(0).map_err(|e| e.to_string())?;
        if receipt_json_bytes < 0 || receipt_json_bytes > MAX_RECEIPT_JSON_BYTES as i64 {
            valid = false;
            break;
        }
        let receipt_json: String = row.get(1).map_err(|e| e.to_string())?;
        let previous_hash: String = row.get(2).map_err(|e| e.to_string())?;
        let record_hash: String = row.get(3).map_err(|e| e.to_string())?;
        if receipt_json.len() > MAX_RECEIPT_JSON_BYTES {
            valid = false;
            break;
        }
        let parsed: ExecutionReceipt = match serde_json::from_str(&receipt_json) {
            Ok(value) => value, Err(_) => { valid = false; break; }
        };
        if validate_receipt(&parsed).is_err() || previous_hash != previous
            || sha256_hex(format!("{previous_hash}:{receipt_json}").as_bytes()) != record_hash {
            valid = false;
            break;
        }
        previous = record_hash;
        entries += 1;
    }
    Ok(ReceiptLedgerStatus {
        entries: entries.saturating_add(archived_entries),
        valid,
        head_sha256: previous,
    })
}

/// Test helper for validating an unarchived in-memory receipt ledger.
#[cfg(test)]
fn verify_receipts_db(db: &Connection) -> Result<ReceiptLedgerStatus, String> {
    verify_receipts_db_with_archive(db, None)
}

fn claim_nonce_tx(
    tx: &Transaction<'_>,
    peer_id: &str,
    nonce: &str,
    expires_at: u64,
    now: u64,
) -> Result<(), String> {
    if peer_id.len() != 64 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Peer replay namespace requires a valid device fingerprint.".into());
    }
    if nonce.len() != 32 || !nonce.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) {
        return Err("Peer nonce must be 32 lowercase hexadecimal characters.".into());
    }
    if expires_at <= now || expires_at.saturating_sub(now) > MAX_NONCE_TTL_SECONDS + 30 {
        return Err("Peer nonce expiry is invalid or exceeds the five-minute protocol limit plus allowed 30-second clock skew.".into());
    }
    tx.execute("DELETE FROM peer_replay_nonces WHERE expires_at <= ?1", params![now as i64])
        .map_err(|e| e.to_string())?;
    let count: i64 = tx.query_row("SELECT COUNT(*) FROM peer_replay_nonces", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count >= MAX_REPLAY_ENTRIES {
        return Err("Persistent peer replay store is full; new peer tasks are fail-closed.".into());
    }
    tx.execute(
        "INSERT INTO peer_replay_nonces(peer_id,nonce,expires_at) VALUES(?1,?2,?3)",
        params![peer_id.to_ascii_lowercase(), nonce, expires_at as i64]
    ).map_err(|e| {
        if e.to_string().contains("UNIQUE") { "Peer task replay detected; nonce was already used.".into() }
        else { format!("Could not persist peer replay nonce: {e}") }
    })?;
    Ok(())
}

#[cfg(test)]
fn claim_nonce_db(db: &mut Connection, peer_id: &str, nonce: &str, expires_at: u64, now: u64) -> Result<(), String> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    claim_nonce_tx(&tx, peer_id, nonce, expires_at, now)?;
    tx.commit().map_err(|e| e.to_string())
}

/// Computes the exact reservation amount used by both the database and RAII guard.
fn cloud_reservation_tokens(prompt_bytes: usize, completion_tokens: u16) -> Result<i64, String> {
    let prompt_tokens = i64::try_from(prompt_bytes)
        .map_err(|_| "Cloud prompt is too large to reserve safely.".to_string())?;
    Ok(prompt_tokens.saturating_add(completion_tokens as i64))
}

fn reserve_budget_db(db: &mut Connection, prompt_bytes: usize, completion_tokens: u16, now: u64) -> Result<CloudBudgetStatus, String> {
    if prompt_bytes == 0 || prompt_bytes > 32 * 1024 || completion_tokens == 0 || completion_tokens > 8_192 {
        return Err("Cloud token reservation request is outside the supported bounds.".into());
    }
    let day = (now / 86_400) as i64;
    // UTF-8 byte length is a conservative tokenizer-independent reservation
    // estimate; reconcile it to provider-reported usage after successful dispatch.
    let reservation = cloud_reservation_tokens(prompt_bytes, completion_tokens)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    tx.execute("INSERT OR IGNORE INTO cloud_budget(utc_day,reserved_tokens) VALUES(?1,0)", params![day])
        .map_err(|e| e.to_string())?;
    let used: i64 = tx.query_row("SELECT reserved_tokens FROM cloud_budget WHERE utc_day=?1", params![day], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let daily_limit: i64 = tx.query_row("SELECT daily_limit_tokens FROM cloud_budget_settings WHERE id=1", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if used.saturating_add(reservation) > daily_limit {
        return Err(format!(
            "Daily cloud token safety limit reached ({used}/{daily_limit} reserved tokens). Try again after the UTC day resets or adjust the local budget limit."
        ));
    }
    let next = used.saturating_add(reservation);
    tx.execute("UPDATE cloud_budget SET reserved_tokens=?1 WHERE utc_day=?2", params![next, day])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CloudBudgetStatus {
        utc_day: day,
        reserved_tokens: next,
        daily_limit_tokens: daily_limit,
        remaining_tokens: daily_limit.saturating_sub(next),
    })
}

/// A daily cloud quota reservation. Unsent requests are refunded on drop;
/// dispatched requests remain charged unless the provider reports actual usage.
pub struct CloudBudgetReservation {
    app: AppHandle,
    utc_day: i64,
    reserved_tokens: i64,
    status: CloudBudgetStatus,
    dispatched: bool,
    settled: bool,
}

impl CloudBudgetReservation {
    /// Returns the budget snapshot produced when this reservation was created.
    pub fn status(&self) -> &CloudBudgetStatus { &self.status }
    /// Records that the provider request has crossed the network dispatch boundary.
    pub fn mark_dispatched(&mut self) { self.dispatched = true; }

    /// Reconcile an authoritative provider usage count. Missing usage keeps the
    /// conservative reservation; lower usage refunds only the unused difference.
    pub fn settle(mut self, actual_tokens: Option<u64>) -> Result<(), String> {
        // Mark terminal before I/O. If SQLite reports an ambiguous commit error,
        // Drop must not retry an aggregate refund and accidentally debit another task.
        self.settled = true;
        if !self.dispatched {
            release_budget_reservation(&self.app, self.utc_day, self.reserved_tokens)?;
        } else if let Some(actual) = actual_tokens {
            settle_budget_reservation(&self.app, self.utc_day, self.reserved_tokens, actual)?;
        }
        Ok(())
    }
}

impl Drop for CloudBudgetReservation {
    fn drop(&mut self) {
        if !self.settled && !self.dispatched {
            let _ = release_budget_reservation(&self.app, self.utc_day, self.reserved_tokens);
        }
    }
}

fn release_budget_reservation(app: &AppHandle, day: i64, reserved: i64) -> Result<(), String> {
    let mut db = open(app)?;
    settle_budget_reservation_db(&mut db, day, reserved, 0)
}

fn settle_budget_reservation(app: &AppHandle, day: i64, reserved: i64, actual: u64) -> Result<(), String> {
    let mut db = open(app)?;
    settle_budget_reservation_db(&mut db, day, reserved, actual.min(i64::MAX as u64) as i64)
}

fn settle_budget_reservation_db(db: &mut Connection, day: i64, reserved: i64, actual: i64) -> Result<(), String> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    let current: i64 = tx.query_row("SELECT reserved_tokens FROM cloud_budget WHERE utc_day=?1", params![day], |row| row.get(0))
        .optional().map_err(|e| e.to_string())?.unwrap_or(0);
    let next = current.saturating_sub(reserved.max(0)).saturating_add(actual.max(0));
    tx.execute("INSERT INTO cloud_budget(utc_day,reserved_tokens) VALUES(?1,?2) ON CONFLICT(utc_day) DO UPDATE SET reserved_tokens=excluded.reserved_tokens", params![day, next])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())
}

/// Atomically reserve a conservative local token allowance before a BYOK request is sent.
/// `prompt_bytes` is a conservative UTF-8 byte-length estimate, not an exact tokenizer count.
pub fn reserve_cloud_tokens(app: &AppHandle, prompt_bytes: usize, completion_tokens: u16) -> Result<CloudBudgetReservation, String> {
    let mut db = open(app)?;
    let now = now_seconds()?;
    let status = reserve_budget_db(&mut db, prompt_bytes, completion_tokens, now)?;
    let reserved_tokens = cloud_reservation_tokens(prompt_bytes, completion_tokens)?;
    Ok(CloudBudgetReservation {
        app: app.clone(), utc_day: status.utc_day, reserved_tokens, status,
        dispatched: false, settled: false,
    })
}

/// Updates the daily BYOK token ceiling, requiring a fresh approval pair for increases.
///
/// The approval is checked against the current value inside the same immediate transaction
/// that writes the new ceiling, so stale confirmations cannot authorize a later change.
/// Updates the local daily cloud-token ceiling inside an immediate SQLite transaction.
///
/// An increase is accepted only when `approved_change` matches both the current stored
/// ceiling and the exact requested ceiling, binding the native confirmation to this write.
/// Decreases and unchanged values do not require an approval tuple.
fn set_cloud_budget_limit_db(
    db: &mut Connection,
    daily_limit: i64,
    now: u64,
    approved_change: Option<(i64, i64)>,
) -> Result<CloudBudgetStatus, String> {
    if !(MIN_DAILY_CLOUD_TOKEN_LIMIT..=MAX_DAILY_CLOUD_TOKEN_LIMIT).contains(&daily_limit) {
        return Err(format!("Daily cloud token limit must be between {MIN_DAILY_CLOUD_TOKEN_LIMIT} and {MAX_DAILY_CLOUD_TOKEN_LIMIT}."));
    }
    let day = (now / 86_400) as i64;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    let current_limit: i64 = tx.query_row(
        "SELECT daily_limit_tokens FROM cloud_budget_settings WHERE id=1",
        [],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;
    match approved_change {
        Some((expected_current, expected_new))
            if expected_current == current_limit
                && expected_new == daily_limit
                && daily_limit > current_limit => {}
        Some(_) => {
            return Err("Cloud budget changed while awaiting native confirmation. Review the current value and try again.".into());
        }
        None if daily_limit > current_limit => {
            return Err("Increasing the daily cloud token limit requires a fresh native confirmation.".into());
        }
        None => {}
    }
    let used: i64 = tx.query_row("SELECT reserved_tokens FROM cloud_budget WHERE utc_day=?1", params![day], |row| row.get(0))
        .optional().map_err(|e| e.to_string())?.unwrap_or(0);
    if daily_limit < used {
        return Err(format!("The new limit cannot be lower than today's {used} already reserved tokens."));
    }
    tx.execute("UPDATE cloud_budget_settings SET daily_limit_tokens=?1 WHERE id=1", params![daily_limit])
        .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(CloudBudgetStatus { utc_day: day, reserved_tokens: used, daily_limit_tokens: daily_limit, remaining_tokens: daily_limit.saturating_sub(used) })
}

/// Set the per-installation UTC-day BYOK token limit. This never changes historical usage.
/// Sets this installation's local UTC-day BYOK token ceiling.
#[tauri::command]
pub async fn set_cloud_budget_limit(app: AppHandle, daily_limit_tokens: i64) -> Result<CloudBudgetStatus, String> {
    if !(MIN_DAILY_CLOUD_TOKEN_LIMIT..=MAX_DAILY_CLOUD_TOKEN_LIMIT).contains(&daily_limit_tokens) {
        return Err(format!("Daily cloud token limit must be between {MIN_DAILY_CLOUD_TOKEN_LIMIT} and {MAX_DAILY_CLOUD_TOKEN_LIMIT}."));
    }

    let before = get_cloud_budget_status(app.clone())?;
    if daily_limit_tokens < before.reserved_tokens {
        return Err(format!(
            "The new limit cannot be lower than today's {} already reserved tokens.",
            before.reserved_tokens
        ));
    }

    let approved_previous_limit = if daily_limit_tokens > before.daily_limit_tokens {
        let approved = confirm_native(
            &app,
            "Approve higher daily cloud budget",
            format!(
                "Increase UJANI's local daily BYOK cloud-token allowance from {} to {} tokens?\n\nToday's already reserved allowance: {} tokens.\n\nA higher limit can permit more requests to external providers and may increase provider charges. This is not a monetary spending cap; actual charges depend on the provider's pricing and usage. This settings change does not send a prompt or credential.\n\nApprove this one-time increase?",
                before.daily_limit_tokens,
                daily_limit_tokens,
                before.reserved_tokens,
            ),
            tokio_util::sync::CancellationToken::new(),
            std::time::Duration::from_secs(120),
        ).await;
        if !approved {
            return Err("The cloud budget increase was declined, cancelled or timed out. No setting was changed.".into());
        }
        Some((before.daily_limit_tokens, daily_limit_tokens))
    } else {
        None
    };

    let input_metadata = serde_json::to_vec(&(
        before.daily_limit_tokens,
        daily_limit_tokens,
        before.reserved_tokens,
    ))
    .map_err(|error| format!("Could not encode cloud-budget audit metadata: {error}"))?;
    crate::with_local_state_receipt(
        &app,
        "cloud_budget.limit.update",
        &input_metadata,
        || {
            let status = set_cloud_budget_limit_db(
                &mut open(&app)?,
                daily_limit_tokens,
                now_seconds()?,
                approved_previous_limit,
            )?;
            let output = serde_json::to_vec(&status)
                .map_err(|error| format!("Could not encode cloud-budget receipt metadata: {error}"))?;
            Ok((status, output))
        },
    )
}

/// Holds one durable ledger slot while a local or cloud inference is in flight.
pub struct ReceiptSlotReservation {
    app: AppHandle,
    task_id: String,
    consumed: bool,
    archive_warning: Option<String>,
}

impl ReceiptSlotReservation {
    /// Warning shown to the user when archival failed but capacity safely remained.
    pub fn archive_warning(&self) -> Option<&str> {
        self.archive_warning.as_deref()
    }

    /// Keep the database reservation alive across a separately invoked external operation.
    /// The database TTL releases abandoned reservations after a process crash.
    pub fn retain_for_external_operation(mut self) -> Option<String> {
        self.consumed = true;
        self.archive_warning.clone()
    }

    /// Persist while returning the still-live reservation on failure, allowing
    /// the caller to retry without attempting to insert a duplicate task slot.
    pub fn persist_recoverable(
        mut self,
        receipt: ExecutionReceipt,
    ) -> Result<String, Box<(Self, String)>> {
        if receipt.task_id != self.task_id {
            return Err(Box::new((
                self,
                "Execution receipt task identifier does not match its reserved ledger slot.".into(),
            )));
        }
        match append_execution_receipt(self.app.clone(), receipt) {
            Ok(result) => {
                self.consumed = true;
                Ok(result)
            }
            Err(error) => Err(Box::new((self, error))),
        }
    }
}

impl Drop for ReceiptSlotReservation {
    fn drop(&mut self) {
        if !self.consumed {
            let _ = release_receipt_slot(&self.app, &self.task_id);
        }
    }
}

#[cfg(test)]
mod updater_install_receipt_tests {
    use super::{parse_updater_install_outcome, valid_updater_install_task_id};
    use ujani_core::ExecutionOutcome;

    #[test]
    fn updater_reservation_expiry_rejects_future_and_expired_timestamps() {
        assert!(super::reservation_is_live(100, 100));
        assert!(super::reservation_is_live(
            100,
            100 + super::RECEIPT_SLOT_TTL_SECONDS,
        ));
        assert!(!super::reservation_is_live(
            100,
            101 + super::RECEIPT_SLOT_TTL_SECONDS,
        ));
        assert!(!super::reservation_is_live(101, 100));
        assert!(!super::reservation_is_live(-1, 100));
    }

    #[test]
    fn updater_install_receipt_ids_are_bounded_and_namespaced() {
        assert!(valid_updater_install_task_id("updater-install-0123456789abcdef0123456789abcdef"));
        assert!(!valid_updater_install_task_id("task-0123456789abcdef"));
        assert!(!valid_updater_install_task_id("updater-install-"));
        assert!(!valid_updater_install_task_id("updater-install-../escape"));
        assert!(!valid_updater_install_task_id("updater-install-0123456789abcdef-not-hex"));
        assert!(!valid_updater_install_task_id(&format!("updater-install-{}", "x".repeat(100))));
    }

    #[test]
    fn updater_install_receipt_accepts_only_bounded_outcomes() {
        assert_eq!(parse_updater_install_outcome("completed"), Ok(ExecutionOutcome::Completed));
        assert_eq!(parse_updater_install_outcome("failed"), Ok(ExecutionOutcome::Failed));
        assert_eq!(parse_updater_install_outcome("cancelled"), Ok(ExecutionOutcome::Cancelled));
        assert_eq!(parse_updater_install_outcome("timed_out"), Ok(ExecutionOutcome::TimedOut));
        assert!(parse_updater_install_outcome("success").is_err());
        assert!(parse_updater_install_outcome("completed; arbitrary").is_err());
    }
}

#[cfg(windows)]
/// Atomically publish a file or directory using Windows write-through rename semantics.
fn move_archive_write_through(from: &Path, to: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    let from_wide: Vec<u16> = from.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    let to_wide: Vec<u16> = to.as_os_str().encode_wide().chain(std::iter::once(0)).collect();
    const MOVEFILE_WRITE_THROUGH: u32 = 0x0000_0008;
    #[link(name = "Kernel32")]
    unsafe extern "system" {
        fn MoveFileExW(existing: *const u16, new_name: *const u16, flags: u32) -> i32;
    }
    // SAFETY: both paths are NUL-terminated UTF-16 buffers that remain alive for the call.
    let moved = unsafe { MoveFileExW(from_wide.as_ptr(), to_wide.as_ptr(), MOVEFILE_WRITE_THROUGH) };
    if moved == 0 {
        return Err(format!("Could not durably publish receipt archive: {}", std::io::Error::last_os_error()));
    }
    Ok(())
}

/// Create the archive directory, using a write-through directory rename on Windows.
fn ensure_receipt_archive_dir(archive_dir: &Path, _nonce: u128) -> Result<bool, String> {
    match fs::symlink_metadata(archive_dir) {
        Ok(metadata) => {
            if metadata.file_type().is_symlink() || !metadata.is_dir() {
                return Err("Receipt archive path must be a real directory, not a symlink or file.".into());
            }
            return Ok(false);
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(format!("Could not inspect receipt archive directory: {error}")),
    }
    let parent = archive_dir.parent()
        .ok_or_else(|| "Receipt archive directory has no parent.".to_string())?;
    fs::create_dir_all(parent).map_err(|e| format!("Could not create receipt archive parent: {e}"))?;
    #[cfg(windows)]
    {
        let temporary = parent.join(format!(".receipt-archive-{_nonce}.tmp"));
        fs::create_dir(&temporary).map_err(|e| format!("Could not create temporary receipt archive directory: {e}"))?;
        if let Err(error) = move_archive_write_through(&temporary, archive_dir) {
            let _ = fs::remove_dir(&temporary);
            if !archive_dir.exists() { return Err(error); }
        }
    }
    #[cfg(not(windows))]
    fs::create_dir_all(archive_dir).map_err(|e| format!("Could not create receipt archive: {e}"))?;
    Ok(true)
}

#[cfg(unix)]
/// Flush archive directory entries and, when newly created, the parent directory entry.
fn sync_receipt_archive_directories(archive_dir: &Path, parent: Option<&Path>) -> Result<(), String> {
    fs::File::open(archive_dir).and_then(|directory| directory.sync_all())
        .map_err(|e| format!("Could not fsync receipt archive directory: {e}"))?;
    if let Some(parent) = parent {
        fs::File::open(parent).and_then(|directory| directory.sync_all())
            .map_err(|e| format!("Could not fsync receipt archive parent directory: {e}"))?;
    }
    Ok(())
}

/// Archive the oldest rows to a fsynced JSONL file before deleting them. The
/// checkpoint keeps the retained chain verifiable across archive rotations.
/// Remove files left behind by a crash before the SQLite archive-index transaction
/// committed. Only unindexed archive files and stale temporary files are eligible.
fn cleanup_orphan_receipt_archives(db: &Connection, archive_dir: &Path) -> Result<(), String> {
    let indexed: HashSet<String> = {
        let mut statement = db.prepare("SELECT archive_file FROM receipt_archive_index")
            .map_err(|e| e.to_string())?;
        let rows = statement.query_map([], |row| row.get(0)).map_err(|e| e.to_string())?;
        rows.collect::<Result<HashSet<_>, _>>().map_err(|e| e.to_string())?
    };
    for entry in fs::read_dir(archive_dir).map_err(|e| format!("Could not inspect receipt archive directory: {e}"))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else { continue; };
        let is_temp = name.starts_with(".receipts-") && name.ends_with(".jsonl.tmp");
        let is_unindexed_archive = name.starts_with("receipts-")
            && name.ends_with(".jsonl")
            && !indexed.contains(&name);
        if !is_temp && !is_unindexed_archive { continue; }
        let metadata = fs::symlink_metadata(entry.path()).map_err(|e| e.to_string())?;
        if metadata.file_type().is_symlink() || !metadata.is_file() { continue; }
        fs::remove_file(entry.path()).map_err(|e| format!("Could not remove orphaned receipt archive: {e}"))?;
    }
    Ok(())
}

fn archive_old_receipts(db: &mut Connection, archive_dir: &Path, now: u64) -> Result<i64, String> {
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    let count: i64 = tx.query_row("SELECT COUNT(*) FROM execution_receipts", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count <= KEEP_AFTER_ARCHIVE { return Ok(0); }
    // Keep the writer's worst-case output within the verifier's per-file
    // byte limit, even when every receipt reaches its maximum accepted size.
    let n = (count - KEEP_AFTER_ARCHIVE).min(MAX_ARCHIVE_RECEIPTS_PER_FILE);
    let previous_checkpoint: Option<String> = tx.query_row(
        "SELECT head_hash FROM receipt_checkpoint WHERE id=1", [], |r| r.get(0)
    ).optional().map_err(|e| e.to_string())?;
    let archive_previous = previous_checkpoint.unwrap_or_else(|| GENESIS_HASH.to_string());
    let archive_nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_nanos()).unwrap_or(now as u128);
    let _archive_dir_created = ensure_receipt_archive_dir(archive_dir, archive_nonce)?;
    cleanup_orphan_receipt_archives(&tx, archive_dir)?;
    let archive_name = format!("receipts-{now}-{count}-{archive_nonce}.jsonl");
    let path = archive_dir.join(&archive_name);
    let temporary_path = archive_dir.join(format!(".{archive_name}.tmp"));
    let mut file = fs::OpenOptions::new().write(true).create_new(true).open(&temporary_path)
        .map_err(|e| format!("Could not create temporary receipt archive file: {e}"))?;
    let mut head = String::new();
    {
        let mut query = tx.prepare(
            "SELECT receipt_json,previous_hash,record_hash FROM execution_receipts ORDER BY id ASC LIMIT ?1"
        ).map_err(|e| e.to_string())?;
        let rows = query.query_map(params![n], |r| Ok((
            r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?
        ))).map_err(|e| e.to_string())?;
        for row in rows {
            let (json, previous_hash, record_hash) = row.map_err(|e| e.to_string())?;
            writeln!(file, "{{\"previous_hash\":\"{previous_hash}\",\"record_hash\":\"{record_hash}\",\"receipt\":{json}}}")
                .map_err(|e| format!("Could not write receipt archive: {e}"))?;
            head = record_hash;
        }
    }
    file.sync_all().map_err(|e| format!("Could not fsync receipt archive: {e}"))?;
    drop(file);
    #[cfg(windows)]
    move_archive_write_through(&temporary_path, &path)?;
    #[cfg(not(windows))]
    fs::rename(&temporary_path, &path).map_err(|e| format!("Could not publish receipt archive: {e}"))?;
    #[cfg(unix)]
    sync_receipt_archive_directories(archive_dir, if _archive_dir_created { archive_dir.parent() } else { None })?;
    let archive_file = path.file_name().and_then(|name| name.to_str())
        .ok_or_else(|| "Receipt archive filename is not valid UTF-8.".to_string())?
        .to_string();
    tx.execute(
        "DELETE FROM execution_receipts WHERE id IN (SELECT id FROM execution_receipts ORDER BY id ASC LIMIT ?1)",
        params![n]
    ).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO receipt_archive_index(archive_file,previous_hash,head_hash,entries,archived_at) VALUES(?1,?2,?3,?4,?5)",
        params![archive_file, archive_previous, head, n, now as i64]
    ).map_err(|e| e.to_string())?;
    tx.execute(
        "INSERT INTO receipt_checkpoint(id,head_hash,archived_entries,archived_at) VALUES(1,?1,?2,?3)
         ON CONFLICT(id) DO UPDATE SET head_hash=excluded.head_hash,
         archived_entries=receipt_checkpoint.archived_entries+excluded.archived_entries,
         archived_at=excluded.archived_at",
        params![head, n, now as i64]
    ).map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(n)
}

/// Reserve one receipt slot, rotating the oldest records before the hard capacity limit.
fn reserve_receipt_slot_db(
    db: &mut Connection, task_id: &str, now: u64, archive_dir: &Path,
) -> Result<Option<String>, String> {
    {
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM receipt_slots WHERE reserved_at <= ?1",
            params![now.saturating_sub(RECEIPT_SLOT_TTL_SECONDS) as i64])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
    }
    let (count, reserved): (i64, i64) = {
        let count = db.query_row("SELECT COUNT(*) FROM execution_receipts", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let reserved = db.query_row("SELECT COUNT(*) FROM receipt_slots", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        (count, reserved)
    };
    let mut archive_warning = None;
    if count.saturating_add(reserved) >= ARCHIVE_TRIGGER {
        if let Err(error) = archive_old_receipts(db, archive_dir, now) {
            // Preserve service while there is still reserved capacity, but never
            // cross the hard provenance limit. The warning is surfaced in task progress.
            if count.saturating_add(reserved) >= MAX_RECEIPTS {
                return Err(format!("Receipt archive failed at hard capacity; inference is paused to preserve provenance: {error}"));
            }
            archive_warning = Some(format!("Receipt archive could not rotate older records: {error}. UJANI continued because receipt capacity remains below its hard limit; check available disk space and storage permissions."));
        }
    }
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
    let already_recorded: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM execution_receipts WHERE task_id=?1)",
        params![task_id],
        |row| row.get(0),
    ).map_err(|e| e.to_string())?;
    if already_recorded {
        return Err("Task identifier already has a persisted execution receipt.".into());
    }
    let count: i64 = tx.query_row("SELECT COUNT(*) FROM execution_receipts", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    let reserved: i64 = tx.query_row("SELECT COUNT(*) FROM receipt_slots", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if count.saturating_add(reserved) >= MAX_RECEIPTS {
        return Err("Receipt archive did not free enough capacity; inference is paused to avoid losing provenance.".into());
    }
    tx.execute("INSERT INTO receipt_slots(task_id,reserved_at) VALUES(?1,?2)",
        params![task_id, now as i64])
        .map_err(|e| format!("Could not reserve execution receipt capacity: {e}"))?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(archive_warning)
}

fn release_receipt_slot_db(db: &Connection, task_id: &str) -> Result<(), String> {
    db.execute("DELETE FROM receipt_slots WHERE task_id=?1", params![task_id])
        .map(|_| ()).map_err(|e| format!("Could not release execution receipt reservation: {e}"))
}

fn release_receipt_slot(app: &AppHandle, task_id: &str) -> Result<(), String> {
    release_receipt_slot_db(&open(app)?, task_id)
}

/// Resolve the application-local directory used for immutable receipt archive files.
fn receipt_archive_dir(app: &AppHandle) -> Result<PathBuf, String> {
    let mut archive_dir = app.path().app_data_dir()
        .map_err(|e| format!("Could not locate receipt archive directory: {e}"))?;
    archive_dir.push("receipt-archive");
    Ok(archive_dir)
}

/// Reserve a durable receipt slot before inference. The reservation is released on drop
/// if the request fails, is cancelled, or never reaches successful receipt persistence.
pub fn reserve_execution_receipt_slot(
    app: &AppHandle,
    task_id: &str,
) -> Result<ReceiptSlotReservation, String> {
    if task_id.is_empty() || task_id.len() > 96
        || !task_id.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
        return Err("Invalid task identifier for execution receipt reservation.".into());
    }
    let now = now_seconds()?;
    let mut db = open(app)?;
    let archive_dir = receipt_archive_dir(app)?;
    let archive_warning = reserve_receipt_slot_db(&mut db, task_id, now, &archive_dir)?;
    Ok(ReceiptSlotReservation { app: app.clone(), task_id: task_id.to_string(), consumed: false, archive_warning })
}

fn reservation_is_live(reserved_at: i64, now: u64) -> bool {
    let Ok(reserved_at) = u64::try_from(reserved_at) else {
        return false;
    };
    // A wall-clock rollback must not turn a future reservation into a live one.
    reserved_at <= now && now - reserved_at <= RECEIPT_SLOT_TTL_SECONDS
}

fn valid_updater_install_task_id(task_id: &str) -> bool {
    let Some(suffix) = task_id.strip_prefix("updater-install-") else {
        return false;
    };
    suffix.len() == 32 && suffix.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn parse_updater_install_outcome(value: &str) -> Result<ExecutionOutcome, String> {
    match value {
        "completed" => Ok(ExecutionOutcome::Completed),
        "failed" => Ok(ExecutionOutcome::Failed),
        "cancelled" => Ok(ExecutionOutcome::Cancelled),
        "timed_out" => Ok(ExecutionOutcome::TimedOut),
        _ => Err("Updater outcome must be completed, failed, cancelled or timed_out.".into()),
    }
}

/// Reserve local receipt capacity before the frontend starts downloading or installing an update.
#[tauri::command]
pub async fn begin_updater_install_receipt(app: AppHandle, task_id: String) -> Result<Option<String>, String> {
    if !valid_updater_install_task_id(&task_id) {
        return Err("Invalid updater installation operation identifier.".into());
    }
    crate::flush_pending_receipts(&app).await;
    let reservation = reserve_execution_receipt_slot(&app, &task_id)?;
    Ok(reservation.retain_for_external_operation())
}

/// Complete the explicitly approved updater operation using only bounded outcome metadata.
#[tauri::command]
pub fn complete_updater_install_receipt(
    app: AppHandle,
    task_id: String,
    outcome: String,
) -> Result<String, String> {
    if !valid_updater_install_task_id(&task_id) {
        return Err("Invalid updater installation operation identifier.".into());
    }
    let outcome = parse_updater_install_outcome(&outcome)?;
    let db = open(&app)?;
    let reserved_at: i64 = db.query_row(
        "SELECT reserved_at FROM receipt_slots WHERE task_id=?1",
        params![task_id],
        |r| r.get(0),
    ).optional().map_err(|e| e.to_string())?
        .ok_or_else(|| "Updater installation receipt reservation is missing or expired.".to_string())?;
    let now = now_seconds()?;
    if reserved_at < 0 || now.saturating_sub(reserved_at as u64) > RECEIPT_SLOT_TTL_SECONDS {
        return Err("Updater installation receipt reservation expired.".into());
    }
    let started_at_unix_ms = (reserved_at as u64).saturating_mul(1_000);
    let completed_at_unix_ms = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(|e| format!("System clock is before Unix epoch: {e}"))?
        .as_millis().max(started_at_unix_ms as u128).min(u64::MAX as u128) as u64;
    let receipt = ExecutionReceipt {
        schema_version: 3,
        task_id: task_id.clone(),
        operation_id: "app.update.install".into(),
        location: ReceiptExecutionLocation::ExternalResource,
        adapter_id: "tauri.updater".into(),
        adapter_version: env!("CARGO_PKG_VERSION").into(),
        model_id: None,
        model_version: None,
        input_sha256: sha256_hex(b"UJANI-UPDATER-INSTALL-USER-REQUEST-V1"),
        output_sha256: sha256_hex(format!("UJANI-UPDATER-INSTALL-OUTCOME-V1:{outcome:?}").as_bytes()),
        started_at_unix_ms,
        completed_at_unix_ms,
        user_approval_id: Some(task_id),
        network_activity: NetworkActivity::unknown(),
        outcome: Some(outcome),
    };
    append_reserved_execution_receipt(&app, &receipt)
}

/// Append a validated execution receipt to the local SQLite hash chain.
pub fn append_execution_receipt(app: AppHandle, receipt: ExecutionReceipt) -> Result<String, String> {
    append_receipt_db(&mut open(&app)?, &receipt, false)
}

/// Append only against the still-live reservation created before an updater side effect.
fn append_reserved_execution_receipt(app: &AppHandle, receipt: &ExecutionReceipt) -> Result<String, String> {
    append_receipt_db(&mut open(app)?, receipt, true)
}

/// Verify the local receipt hash chain and return its entry count and head hash.
/// Verifies the local execution receipt ledger and returns its integrity summary.
#[tauri::command]
pub fn verify_execution_receipt_ledger(app: AppHandle) -> Result<ReceiptLedgerStatus, String> {
    let archive_dir = receipt_archive_dir(&app)?;
    let Some(db) = open_existing_read_only(&app)? else {
        return empty_receipt_ledger_status(&archive_dir);
    };
    verify_receipts_db_with_archive(&db, Some(&archive_dir))
}

/// Return the latest 50 metadata-only receipts, refusing to display an invalid ledger.
/// Lists locally retained execution receipts after verifying the ledger chain.
#[tauri::command]
pub fn list_execution_receipts(app: AppHandle) -> Result<Vec<ReceiptLedgerEntry>, String> {
    let archive_dir = receipt_archive_dir(&app)?;
    let Some(db) = open_existing_read_only(&app)? else {
        empty_receipt_ledger_status(&archive_dir)?;
        return Ok(Vec::new());
    };
    let status = verify_receipts_db_with_archive(&db, Some(&archive_dir))?;
    if !status.valid {
        return Err("Execution receipt ledger integrity check failed; receipts are hidden until the store is investigated.".into());
    }
    let mut statement = db.prepare(
        "SELECT receipt_json,record_hash FROM execution_receipts ORDER BY id DESC LIMIT 50"
    ).map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok((
        row.get::<_, String>(0)?,
        row.get::<_, String>(1)?,
    ))).map_err(|e| e.to_string())?;
    let mut entries = Vec::new();
    for row in rows {
        let (json, record_hash) = row.map_err(|e| e.to_string())?;
        let receipt: ExecutionReceipt = serde_json::from_str(&json)
            .map_err(|_| "Receipt ledger contains an unreadable entry.".to_string())?;
        validate_receipt(&receipt)
            .map_err(|_| "Receipt ledger contains an invalid entry.".to_string())?;
        entries.push(ReceiptLedgerEntry { receipt, record_hash });
    }
    Ok(entries)
}

/// Return the current UTC-day token reservation for this installation.
/// Returns the current installation-local cloud budget and remaining allowance.
#[tauri::command]
pub fn get_cloud_budget_status(app: AppHandle) -> Result<CloudBudgetStatus, String> {
    let day = (now_seconds()? / 86_400) as i64;
    let db = open_existing_read_only(&app)?;
    cloud_budget_status_from_db(db.as_ref(), day)
}


/// Public identity and local trust state for an enrolled UJANI peer.
/// Locally enrolled peer metadata; this type does not authorize remote execution.
#[derive(Debug, Clone, Serialize)]
pub struct TrustedPeer {
    pub peer_id: String,
    pub public_key_hex: String,
    pub label: String,
    pub enrolled_at: i64,
    pub revoked_at: Option<i64>,
}

fn decode_public_key(value: &str) -> Result<[u8; 32], String> {
    if value.len() != 64 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Peer public key must be 32 bytes encoded as 64 hexadecimal characters.".into());
    }
    let mut bytes = [0_u8; 32];
    for (index, chunk) in value.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let pair = std::str::from_utf8(chunk).map_err(|_| "Invalid public key encoding.")?;
        bytes[index] = u8::from_str_radix(pair, 16).map_err(|_| "Invalid public key encoding.")?;
    }
    Ok(bytes)
}

/// Enrol an Ed25519 peer key only after native device-owner confirmation.
/// Creates a local trusted-peer record after explicit native confirmation.
#[tauri::command]
pub async fn enroll_trusted_peer(
    app: AppHandle,
    peer_id: String,
    public_key_hex: String,
    label: String,
) -> Result<TrustedPeer, String> {
    if label.trim().is_empty() || label.len() > 64 || label.chars().any(char::is_control) {
        return Err("Peer label must be 1–64 printable characters.".into());
    }
    if peer_id.len() != 64 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid peer fingerprint.".into());
    }
    let public = decode_public_key(&public_key_hex)?;
    VerifyingKey::from_bytes(&public).map_err(|_| "Peer Ed25519 public key is invalid.".to_string())?;
    let expected_id = sha256_hex(&public);
    if peer_id.to_ascii_lowercase() != expected_id {
        return Err("Peer identifier does not match the supplied public key.".into());
    }
    let label = label.trim().to_string();
    let approved = confirm_native(&app, "Approve trusted device enrollment", format!("Trust this device for UJANI peer tasks?\n\nDevice: {label}\nFingerprint: {expected_id}"), tokio_util::sync::CancellationToken::new(), std::time::Duration::from_secs(120)).await;
    if !approved {
        return Err("Peer enrollment was not approved by the device owner.".into());
    }
    let input_metadata = serde_json::to_vec(&(
        expected_id.as_str(),
        sha256_hex(&public),
        label.as_str(),
    ))
    .map_err(|error| format!("Could not encode peer-enrollment audit metadata: {error}"))?;
    crate::with_local_state_receipt(&app, "peer.trust.enroll", &input_metadata, || {
        let now = now_seconds()? as i64;
        let db = open(&app)?;
        db.execute(
            "INSERT INTO trusted_peers(peer_id,public_key_hex,label,enrolled_at,revoked_at)
             VALUES(?1,?2,?3,?4,NULL)
             ON CONFLICT(peer_id) DO UPDATE SET public_key_hex=excluded.public_key_hex,label=excluded.label,revoked_at=NULL",
            params![expected_id, public_key_hex.to_ascii_lowercase(), label, now]
        ).map_err(|e| format!("Could not enrol trusted peer: {e}"))?;
        let peer = TrustedPeer {
            peer_id: expected_id,
            public_key_hex: public_key_hex.to_ascii_lowercase(),
            label,
            enrolled_at: now,
            revoked_at: None,
        };
        let output = serde_json::to_vec(&(
            peer.peer_id.as_str(),
            sha256_hex(public.as_slice()),
            peer.label.as_str(),
            peer.enrolled_at,
        ))
        .map_err(|error| format!("Could not encode peer-enrollment receipt metadata: {error}"))?;
        Ok((peer, output))
    })
}

/// Check whether a peer fingerprint is currently enrolled and not revoked.
pub fn is_active_trusted_peer(app: &AppHandle, peer_id: &str) -> Result<bool, String> {
    if peer_id.len() != 64 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid peer fingerprint.".into());
    }
    let db = open(app)?;
    let count: i64 = db.query_row(
        "SELECT COUNT(*) FROM trusted_peers WHERE peer_id=?1 AND revoked_at IS NULL",
        params![peer_id.to_ascii_lowercase()], |row| row.get(0)
    ).map_err(|e| e.to_string())?;
    Ok(count == 1)
}

/// Revoke an enrolled peer after native device-owner confirmation.
/// Revokes one local peer record so its future envelopes are rejected.
#[tauri::command]
pub async fn revoke_trusted_peer(app: AppHandle, peer_id: String) -> Result<bool, String> {
    if peer_id.len() != 64 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid peer identifier.".into());
    }
    let approved = confirm_native(&app, "Confirm device revocation", format!("Revoke this trusted UJANI device?\n\nFingerprint: {peer_id}"), tokio_util::sync::CancellationToken::new(), std::time::Duration::from_secs(120)).await;
    if !approved { return Err("Peer revocation was cancelled.".into()); }
    let input_metadata = peer_id.to_ascii_lowercase().into_bytes();
    crate::with_local_state_receipt(&app, "peer.trust.revoke", &input_metadata, || {
        let changed = open(&app)?.execute(
            "UPDATE trusted_peers SET revoked_at=?1 WHERE peer_id=?2 AND revoked_at IS NULL",
            params![now_seconds()? as i64, peer_id.to_ascii_lowercase()]
        ).map_err(|e| format!("Could not revoke trusted peer: {e}"))?;
        let revoked = changed == 1;
        Ok((revoked, vec![u8::from(revoked)]))
    })
}

/// List enrolled peer public keys and their local revocation state.
/// Lists locally enrolled peer metadata without exposing private key material.
#[tauri::command]
pub fn list_trusted_peers(app: AppHandle) -> Result<Vec<TrustedPeer>, String> {
    let db = open(&app)?;
    let mut statement = db.prepare(
        "SELECT peer_id,public_key_hex,label,enrolled_at,revoked_at FROM trusted_peers ORDER BY enrolled_at DESC"
    ).map_err(|e| e.to_string())?;
    let rows = statement.query_map([], |row| Ok(TrustedPeer {
        peer_id: row.get(0)?, public_key_hex: row.get(1)?, label: row.get(2)?,
        enrolled_at: row.get(3)?, revoked_at: row.get(4)?,
    })).map_err(|e| e.to_string())?;
    rows.collect::<Result<Vec<_>, _>>().map_err(|e| e.to_string())
}


/// Verify a signed task from an enrolled, non-revoked peer and persist its nonce
/// before returning. This authenticates an envelope only; no peer transport or
/// Verify a recipient-bound signed peer envelope and atomically claim its replay nonce.
/// This validates authorization only; encrypted transport and remote task execution are not implemented.
/// Verifies a signed peer envelope and atomically claims its replay nonce.
#[tauri::command]
pub fn verify_and_claim_peer_envelope(
    app: AppHandle,
    peer_id: String,
    signed: SignedTaskEnvelope,
    payload: Vec<u8>,
) -> Result<(), String> {
    if peer_id.len() != 64 || !peer_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err("Invalid peer identifier.".into());
    }
    if payload.len() > 10 * 1024 * 1024 {
        return Err("Peer payload exceeds the 10 MiB verification limit.".into());
    }
    let input_metadata = serde_json::to_vec(&(
        peer_id.to_ascii_lowercase(),
        signed.envelope.task_id.as_str(),
        signed.envelope.operation.as_str(),
        signed.envelope.input_sha256.as_str(),
        signed.envelope.nonce.as_str(),
        signed.envelope.expires_at,
        &signed.envelope.requested_scopes,
    ))
    .map_err(|error| format!("Could not encode peer-envelope audit metadata: {error}"))?;
    crate::with_local_state_receipt(&app, "peer.envelope.claim", &input_metadata, || {
        let mut db = open(&app)?;
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).map_err(|e| e.to_string())?;
        let public_key_hex: String = tx.query_row(
            "SELECT public_key_hex FROM trusted_peers WHERE peer_id=?1 AND revoked_at IS NULL",
            params![peer_id.to_ascii_lowercase()], |row| row.get(0)
        ).optional().map_err(|e| e.to_string())?
          .ok_or_else(|| "Peer is not enrolled or has been revoked.".to_string())?;
        let public = decode_public_key(&public_key_hex)?;
        let key = VerifyingKey::from_bytes(&public)
            .map_err(|_| "Stored peer public key is invalid.".to_string())?;
        if sha256_hex(&public) != peer_id.to_ascii_lowercase() {
            return Err("Stored peer identity fingerprint does not match its public key.".into());
        }
        let local_identity = crate::device_identity::load_existing_device_identity()?
            .ok_or_else(|| "This device has no enrolled signing identity.".to_string())?;
        if signed.envelope.recipient_device_id != local_identity.device_id {
            return Err("Signed peer task is addressed to a different UJANI device.".into());
        }
        signed.verify_payload(&payload).map_err(|e| format!("Peer payload rejected: {e:?}"))?;
        let operations = registered_operations().into_iter().map(|operation| operation.id).collect::<HashSet<_>>();
        let now = now_seconds()?;
        signed.verify(&key, now, &mut ReplayGuard::default(), &operations)
            .map_err(|e| format!("Peer task signature or policy rejected: {e:?}"))?;
        claim_nonce_tx(&tx, &peer_id, &signed.envelope.nonce, signed.envelope.expires_at, now)?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(((), b"peer-envelope-replay-nonce-claimed".to_vec()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use ujani_core::{ReceiptExecutionLocation, ExecutionReceipt};

    fn db() -> Connection { let c = Connection::open_in_memory().unwrap(); initialize(&c).unwrap(); c }
    fn receipt(task_id: &str) -> ExecutionReceipt {
        ExecutionReceipt {
            schema_version: 1, task_id: task_id.into(), operation_id: "document.summarize".into(),
            location: ReceiptExecutionLocation::LocalCpu, adapter_id: "ollama.local".into(),
            adapter_version: "1.0.0".into(), model_id: Some("qwen2.5".into()),
            model_version: Some("local-runtime".into()), input_sha256: sha256_hex(b"input"),
            output_sha256: sha256_hex(b"output"), started_at_unix_ms: 1_000,
            completed_at_unix_ms: 2_000, user_approval_id: None,
            network_activity: ujani_core::NetworkActivity::unknown(),
            outcome: None,
        }
    }

    #[test]
    fn immediate_local_state_transaction_commits_and_rolls_back() {
        let mut db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE lock_test(value INTEGER NOT NULL);")
            .unwrap();

        let committed = with_immediate_state_transaction(&mut db, |transaction| {
            transaction
                .execute("INSERT INTO lock_test(value) VALUES(1)", [])
                .map_err(|error| error.to_string())?;
            Ok(1)
        })
        .unwrap();
        assert_eq!(committed, 1);

        let failed = with_immediate_state_transaction(&mut db, |transaction| {
            transaction
                .execute("INSERT INTO lock_test(value) VALUES(2)", [])
                .map_err(|error| error.to_string())?;
            Err::<(), String>("simulated local-state failure".to_string())
        });
        assert!(failed.is_err());

        let values: Vec<i64> = db
            .prepare("SELECT value FROM lock_test ORDER BY value")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(values, vec![1]);
    }

    #[test]
    fn receipt_append_is_idempotent_for_the_same_task_identifier() {
        let mut db = db();
        let first = receipt("task-idempotent");
        let first_hash = append_receipt_db(&mut db, &first, false).unwrap();
        assert!(reserve_receipt_slot_db(&mut db, "task-idempotent", 3_000, &std::env::temp_dir()).is_err());
        let retry_hash = append_receipt_db(&mut db, &first, false).unwrap();
        assert_eq!(first_hash, retry_hash);
        let reserved: i64 = db.query_row("SELECT COUNT(*) FROM receipt_slots", [], |row| row.get(0)).unwrap();
        assert_eq!(reserved, 0);
        let mut changed = receipt("task-idempotent");
        changed.output_sha256 = sha256_hex(b"different-output");
        assert!(append_receipt_db(&mut db, &changed, false).is_err());
        let status = verify_receipts_db(&db).unwrap();
        assert!(status.valid);
        assert_eq!(status.entries, 1);
    }

    #[test]
    fn updater_receipt_append_requires_its_original_live_reservation() {
        let mut db = db();
        let task_id = "updater-install-0123456789abcdef0123456789abcdef";
        let item = receipt(task_id);
        assert!(
            append_receipt_db(&mut db, &item, true).is_err(),
            "an updater receipt must not append without its reservation"
        );

        let reserved_at = now_seconds().unwrap() as i64;
        db.execute(
            "INSERT INTO receipt_slots(task_id,reserved_at) VALUES(?1,?2)",
            params![task_id, reserved_at],
        )
        .unwrap();
        append_receipt_db(&mut db, &item, true).unwrap();
        let remaining: i64 = db.query_row(
            "SELECT COUNT(*) FROM receipt_slots WHERE task_id=?1",
            params![task_id],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(remaining, 0, "successful append must consume the reserved slot");
    }

    #[test]
    fn receipt_ledger_appends_and_verifies_hash_chain() {
        let mut db = db();
        append_receipt_db(&mut db, &receipt("task-1"), false).unwrap();
        append_receipt_db(&mut db, &receipt("task-2"), false).unwrap();
        let status = verify_receipts_db(&db).unwrap();
        assert!(status.valid);
        assert_eq!(status.entries, 2);
        assert_ne!(status.head_sha256, GENESIS_HASH);
    }

    #[test]
    fn receipt_ledger_detects_row_tampering() {
        let mut db = db();
        append_receipt_db(&mut db, &receipt("task-1"), false).unwrap();
        db.execute("UPDATE execution_receipts SET receipt_json='{}' WHERE id=1", []).unwrap();
        assert!(!verify_receipts_db(&db).unwrap().valid);
    }

    #[test]
    fn receipt_ledger_rejects_oversized_stored_receipt_json() {
        let db = db();
        let item = receipt("task-oversized-row");
        let mut json = serde_json::to_string(&item).unwrap();
        json.push_str(&" ".repeat(MAX_RECEIPT_JSON_BYTES + 1 - json.len()));
        let record_hash = sha256_hex(format!("{GENESIS_HASH}:{json}").as_bytes());
        db.execute(
            "INSERT INTO execution_receipts(task_id,receipt_json,previous_hash,record_hash) VALUES(?1,?2,?3,?4)",
            params![item.task_id, json, GENESIS_HASH, record_hash],
        )
        .unwrap();

        let status = verify_receipts_db(&db).unwrap();
        assert!(!status.valid, "oversized stored receipt must fail closed");
    }

    #[test]
    fn receipt_ledger_rejects_rows_above_hard_capacity_before_iteration() {
        let mut db = db();
        let tx = db.transaction_with_behavior(TransactionBehavior::Immediate).unwrap();
        {
            let mut insert = tx.prepare(
                "INSERT INTO execution_receipts(task_id,receipt_json,previous_hash,record_hash) VALUES(?1,'{}',?2,?2)",
            ).unwrap();
            for index in 0..=MAX_RECEIPTS {
                insert.execute(params![format!("over-capacity-{index}"), GENESIS_HASH]).unwrap();
            }
        }
        tx.commit().unwrap();

        let status = verify_receipts_db(&db).unwrap();
        assert!(!status.valid, "over-capacity retained ledger must fail closed");
        assert_eq!(status.entries, MAX_RECEIPTS + 1);
    }

    #[test]
    fn receipt_archive_batch_worst_case_fits_verifier_file_limit() {
        let maximum_bytes = (MAX_ARCHIVE_RECEIPTS_PER_FILE as usize)
            .saturating_mul(MAX_ARCHIVE_RECEIPT_LINE_BYTES);
        assert!(maximum_bytes <= MAX_ARCHIVE_FILE_BYTES as usize);
        assert!(
            (MAX_ARCHIVE_RECEIPTS_PER_FILE as usize + 1)
                .saturating_mul(MAX_ARCHIVE_RECEIPT_LINE_BYTES)
                > MAX_ARCHIVE_FILE_BYTES as usize
        );
    }

    #[test]
    fn receipt_ledger_rejects_negative_archived_checkpoint_count() {
        let db = db();
        db.execute(
            "INSERT INTO receipt_checkpoint(id,head_hash,archived_entries,archived_at) VALUES(1,?1,-1,0)",
            params![GENESIS_HASH],
        )
        .unwrap();

        let status = verify_receipts_db(&db).unwrap();
        assert!(!status.valid, "negative archive checkpoint counts must fail closed");
        assert_eq!(status.entries, 0, "invalid checkpoint metadata must not report a negative entry count");
    }

    #[test]
    fn receipt_archive_verifier_rejects_oversized_jsonl_line() {
        let db = db();
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let archive_dir = std::env::temp_dir().join(format!("ujani-receipt-line-limit-{unique}"));
        fs::create_dir_all(&archive_dir).unwrap();

        let item = receipt("task-oversized-archive-line");
        let receipt_json = serde_json::to_string(&item).unwrap();
        let record_hash = sha256_hex(format!("{GENESIS_HASH}:{receipt_json}").as_bytes());
        let archive_record = serde_json::json!({
            "previous_hash": GENESIS_HASH,
            "record_hash": record_hash,
            "receipt": item,
        });
        let mut line = serde_json::to_string(&archive_record).unwrap();
        line.push_str(&" ".repeat(MAX_ARCHIVE_RECEIPT_LINE_BYTES + 1 - line.len()));
        fs::write(archive_dir.join("receipts-oversized.jsonl"), line).unwrap();
        db.execute(
            "INSERT INTO receipt_archive_index(archive_file,previous_hash,head_hash,entries,archived_at) VALUES(?1,?2,?3,1,0)",
            params!["receipts-oversized.jsonl", GENESIS_HASH, record_hash],
        )
        .unwrap();

        let (valid, count, head) = verify_archive_index(&db, &archive_dir).unwrap();
        assert!(!valid, "oversized archive line must fail closed");
        assert_eq!(count, 0);
        assert_eq!(head, GENESIS_HASH);
        fs::remove_dir_all(archive_dir).unwrap();
    }

    #[test]
    fn bounded_archive_line_reader_enforces_limit_before_extending_buffer() {
        let exact = vec![b'a'; MAX_ARCHIVE_RECEIPT_LINE_BYTES];
        let mut exact_reader = std::io::Cursor::new(exact);
        let line = read_bounded_archive_line(&mut exact_reader).unwrap().unwrap();
        assert_eq!(line.len(), MAX_ARCHIVE_RECEIPT_LINE_BYTES);
        assert!(read_bounded_archive_line(&mut exact_reader).unwrap().is_none());

        let oversized = vec![b'a'; MAX_ARCHIVE_RECEIPT_LINE_BYTES + 1];
        let mut oversized_reader = std::io::Cursor::new(oversized);
        let error = read_bounded_archive_line(&mut oversized_reader).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidData);
    }
    #[test]
    fn persistent_replay_nonce_rejects_duplicate_and_prunes_expired() {
        let mut db = db();
        let nonce_owned = format!("{:032x}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
        let nonce = nonce_owned.as_str();
        let peer_a = "a".repeat(64);
        let peer_b = "b".repeat(64);
        assert!(claim_nonce_db(&mut db, &peer_a, nonce, 200, 100).is_ok());
        assert!(claim_nonce_db(&mut db, &peer_a, nonce, 200, 100).is_err());
        assert!(claim_nonce_db(&mut db, &peer_b, nonce, 200, 100).is_ok());
        let skew_nonce = "b".repeat(32);
        let too_far_nonce = "c".repeat(32);
        assert!(claim_nonce_db(&mut db, &peer_a, &skew_nonce, 430, 100).is_ok());
        assert!(claim_nonce_db(&mut db, &peer_a, &too_far_nonce, 431, 100).is_err());
        assert!(claim_nonce_db(&mut db, &peer_a, nonce, 400, 201).is_ok());
    }


    #[test]
    fn trusted_peer_public_key_must_be_exactly_32_bytes() {
        assert!(decode_public_key(&"a".repeat(64)).is_ok());
        assert!(decode_public_key("abc").is_err());
        assert!(decode_public_key(&"z".repeat(64)).is_err());
    }

    #[test]
    fn receipt_slot_reservations_are_atomic_and_expire_after_crashes() {
        let mut db = db();
        let archive_dir = std::env::temp_dir();
        assert!(reserve_receipt_slot_db(&mut db, "task-one", 1_000, &archive_dir).is_ok());
        assert!(reserve_receipt_slot_db(&mut db, "task-one", 1_001, &archive_dir).is_err());
        assert_eq!(db.query_row("SELECT COUNT(*) FROM receipt_slots", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        assert!(release_receipt_slot_db(&db, "task-one").is_ok());
        assert!(reserve_receipt_slot_db(&mut db, "task-two", 2_000, &archive_dir).is_ok());
        assert!(reserve_receipt_slot_db(&mut db, "task-three", 2_901, &archive_dir).is_ok());
        assert_eq!(db.query_row("SELECT COUNT(*) FROM receipt_slots", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
    }

    fn seed_receipts(db: &mut Connection, count: i64) {
        let tx = db.transaction().unwrap();
        let mut previous = GENESIS_HASH.to_string();
        for index in 0..count {
            let item = receipt(&format!("capacity-{index}"));
            let json = serde_json::to_string(&item).unwrap();
            let hash = sha256_hex(format!("{previous}:{json}").as_bytes());
            tx.execute(
                "INSERT INTO execution_receipts(task_id,receipt_json,previous_hash,record_hash) VALUES(?1,?2,?3,?4)",
                params![item.task_id, json, previous, hash],
            ).unwrap();
            previous = hash;
        }
        tx.commit().unwrap();
    }

    #[test]
    fn archive_failure_warns_but_reserves_while_below_hard_capacity() {
        let mut db = db();
        seed_receipts(&mut db, ARCHIVE_TRIGGER);
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let archive_path = std::env::temp_dir().join(format!("ujani-archive-blocked-{unique}"));
        fs::write(&archive_path, b"not a directory").unwrap();
        let warning = reserve_receipt_slot_db(&mut db, "task-with-warning", 4_000, &archive_path).unwrap();
        assert!(warning.unwrap().contains("continued because receipt capacity remains below its hard limit"));
        let reserved: i64 = db.query_row("SELECT COUNT(*) FROM receipt_slots", [], |row| row.get(0)).unwrap();
        assert_eq!(reserved, 1);
        fs::remove_file(archive_path).unwrap();
    }

    #[test]
    fn archive_failure_fails_closed_at_hard_capacity() {
        let mut db = db();
        seed_receipts(&mut db, MAX_RECEIPTS);
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let archive_path = std::env::temp_dir().join(format!("ujani-archive-blocked-hard-{unique}"));
        fs::write(&archive_path, b"not a directory").unwrap();
        let error = reserve_receipt_slot_db(&mut db, "task-at-hard-limit", 4_000, &archive_path).unwrap_err();
        assert!(error.contains("Receipt archive failed at hard capacity"));
        let reserved: i64 = db.query_row("SELECT COUNT(*) FROM receipt_slots", [], |row| row.get(0)).unwrap();
        assert_eq!(reserved, 0);
        fs::remove_file(archive_path).unwrap();
    }

    #[test]
    fn receipt_archive_cleanup_removes_only_unindexed_or_temporary_files() {
        let db = db();
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let archive_dir = std::env::temp_dir().join(format!("ujani-receipt-cleanup-{unique}"));
        fs::create_dir_all(&archive_dir).unwrap();
        let indexed = "receipts-indexed.jsonl";
        let orphan = "receipts-orphan.jsonl";
        let temporary = ".receipts-interrupted.jsonl.tmp";
        for name in [indexed, orphan, temporary] {
            fs::write(archive_dir.join(name), b"test").unwrap();
        }
        db.execute(
            "INSERT INTO receipt_archive_index(archive_file,previous_hash,head_hash,entries,archived_at) VALUES(?1,?2,?3,0,0)",
            params![indexed, GENESIS_HASH, GENESIS_HASH]
        ).unwrap();
        cleanup_orphan_receipt_archives(&db, &archive_dir).unwrap();
        assert!(archive_dir.join(indexed).exists());
        assert!(!archive_dir.join(orphan).exists());
        assert!(!archive_dir.join(temporary).exists());
        fs::remove_dir_all(archive_dir).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn receipt_archive_directory_rejects_symlink() {
        use std::os::unix::fs::symlink;
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let root = std::env::temp_dir().join(format!("ujani-receipt-archive-symlink-{unique}"));
        let real = root.join("real");
        let archive = root.join("receipt-archive");
        fs::create_dir_all(&real).unwrap();
        symlink(&real, &archive).unwrap();
        assert!(ensure_receipt_archive_dir(&archive, unique).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn receipt_archive_verifier_rejects_path_traversal_names() {
        let db = db();
        db.execute(
            "INSERT INTO receipt_archive_index(archive_file,previous_hash,head_hash,entries,archived_at) VALUES(?1,?2,?3,0,0)",
            params!["..", GENESIS_HASH, GENESIS_HASH]
        ).unwrap();
        let archive_dir = std::env::temp_dir().join("ujani-receipt-archive-path-test");
        let (valid, count, head) = verify_archive_index(&db, &archive_dir).unwrap();
        assert!(!valid);
        assert_eq!(count, 0);
        assert_eq!(head, GENESIS_HASH);
    }

    #[test]
    fn receipt_ledger_archives_old_rows_and_verifies_the_checkpoint_chain() {
        #[derive(serde::Deserialize)]
        struct ArchivedReceipt {
            previous_hash: String,
            record_hash: String,
            receipt: ExecutionReceipt,
        }

        let mut db = db();
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let archive_dir = std::env::temp_dir().join(format!("ujani-receipt-archive-test-{unique}"));
        let mut previous = GENESIS_HASH.to_string();
        for index in 0..ARCHIVE_TRIGGER {
            let item = receipt(&format!("old-{index}"));
            let json = serde_json::to_string(&item).unwrap();
            let hash = sha256_hex(format!("{previous}:{json}").as_bytes());
            db.execute(
                "INSERT INTO execution_receipts(task_id,receipt_json,previous_hash,record_hash) VALUES(?1,?2,?3,?4)",
                params![item.task_id, json, previous, hash]
            ).unwrap();
            previous = hash;
        }

        reserve_receipt_slot_db(&mut db, "task-new", 3_000, &archive_dir).unwrap();
        let archived_batch = (ARCHIVE_TRIGGER - KEEP_AFTER_ARCHIVE)
            .min(MAX_ARCHIVE_RECEIPTS_PER_FILE);
        let retained: i64 = db.query_row("SELECT COUNT(*) FROM execution_receipts", [], |r| r.get(0)).unwrap();
        assert_eq!(retained, ARCHIVE_TRIGGER - archived_batch);
        let status = verify_receipts_db_with_archive(&db, Some(&archive_dir)).unwrap();
        assert!(status.valid);
        assert_eq!(status.entries, ARCHIVE_TRIGGER);
        assert_eq!(status.head_sha256, previous);

        let archive_path = fs::read_dir(&archive_dir).unwrap().next().unwrap().unwrap().path();
        let archived_text = fs::read_to_string(&archive_path).unwrap();
        let mut archive_previous = GENESIS_HASH.to_string();
        let mut archived_count = 0_i64;
        for line in archived_text.lines() {
            let row: ArchivedReceipt = serde_json::from_str(line).unwrap();
            let json = serde_json::to_string(&row.receipt).unwrap();
            assert_eq!(row.previous_hash, archive_previous);
            assert_eq!(sha256_hex(format!("{}:{json}", row.previous_hash).as_bytes()), row.record_hash);
            archive_previous = row.record_hash;
            archived_count += 1;
        }
        assert_eq!(archived_count, archived_batch);
        let checkpoint_head: String = db.query_row(
            "SELECT head_hash FROM receipt_checkpoint WHERE id=1", [], |row| row.get(0)
        ).unwrap();
        assert_eq!(archive_previous, checkpoint_head);

        append_receipt_db(&mut db, &receipt("task-new"), false).unwrap();
        assert!(verify_receipts_db_with_archive(&db, Some(&archive_dir)).unwrap().valid);
        fs::remove_dir_all(archive_dir).unwrap();
    }

#[test]
    fn cloud_budget_limit_is_configurable_and_cannot_drop_below_reserved_usage() {
        let mut db = db();
        let configured = set_cloud_budget_limit_db(&mut db, 100_000, 86_400, None).unwrap();
        assert_eq!(configured.daily_limit_tokens, 100_000);
        let used = reserve_budget_db(&mut db, 4_000, 8_192, 86_400).unwrap();
        assert_eq!(used.reserved_tokens, 12_192);
        assert!(set_cloud_budget_limit_db(&mut db, 10_000, 86_400, None).is_err());
        let status = set_cloud_budget_limit_db(&mut db, 50_000, 86_400, None).unwrap();
        assert_eq!(status.remaining_tokens, 37_808);
        assert!(set_cloud_budget_limit_db(&mut db, 5_000_001, 86_400, None).is_err());
    }

    #[test]
    fn cloud_budget_increases_require_fresh_approval_bound_to_previous_limit() {
        let mut db = db();

        let denied = set_cloud_budget_limit_db(&mut db, 300_000, 86_400, None).unwrap_err();
        assert!(denied.contains("fresh native confirmation"));
        let wrong_target = set_cloud_budget_limit_db(
            &mut db,
            350_000,
            86_400,
            Some((250_000, 300_000)),
        ).unwrap_err();
        assert!(wrong_target.contains("changed while awaiting native confirmation"));

        let unchanged: i64 = db.query_row(
            "SELECT daily_limit_tokens FROM cloud_budget_settings WHERE id=1",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(unchanged, 250_000);

        let approved = set_cloud_budget_limit_db(&mut db, 300_000, 86_400, Some((250_000, 300_000))).unwrap();
        assert_eq!(approved.daily_limit_tokens, 300_000);

        let stale = set_cloud_budget_limit_db(&mut db, 350_000, 86_400, Some((250_000, 350_000))).unwrap_err();
        assert!(stale.contains("changed while awaiting native confirmation"));
        let still_current: i64 = db.query_row(
            "SELECT daily_limit_tokens FROM cloud_budget_settings WHERE id=1",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(still_current, 300_000);
    }

    #[test]
    fn cloud_budget_settlement_refunds_only_unused_reservation() {
        let mut db = db();
        let day = 1_i64;
        reserve_budget_db(&mut db, 4_000, 8_000, day as u64 * 86_400).unwrap();
        reserve_budget_db(&mut db, 1_000, 1_000, day as u64 * 86_400).unwrap();
        settle_budget_reservation_db(&mut db, day, 12_000, 3_000).unwrap();
        let used: i64 = db.query_row("SELECT reserved_tokens FROM cloud_budget WHERE utc_day=?1", params![day], |row| row.get(0)).unwrap();
        assert_eq!(used, 5_000);
    }

    #[test]
    fn cloud_budget_refunds_a_reservation_that_was_never_dispatched() {
        let mut db = db();
        let day = 1_i64;
        reserve_budget_db(&mut db, 2_000, 2_000, day as u64 * 86_400).unwrap();
        settle_budget_reservation_db(&mut db, day, 4_000, 0).unwrap();
        let used: i64 = db.query_row("SELECT reserved_tokens FROM cloud_budget WHERE utc_day=?1", params![day], |row| row.get(0)).unwrap();
        assert_eq!(used, 0);
    }

        #[test]
    fn cloud_budget_reserves_tokens_atomically_and_fails_closed() {
        let mut db = db();
        let status = reserve_budget_db(&mut db, 4_000, 8_192, 86_400).unwrap();
        assert_eq!(status.reserved_tokens, 12_192);
        for _ in 0..5 { reserve_budget_db(&mut db, 32 * 1024, 8_192, 86_400).unwrap(); }
        assert!(reserve_budget_db(&mut db, 32 * 1024, 8_192, 86_400).is_err());
        let next_day = reserve_budget_db(&mut db, 100, 100, 172_800).unwrap();
        assert_eq!(next_day.reserved_tokens, 200);
    }
}

#[cfg(test)]
mod self_evolution_approval_nonce_tests {
    use super::*;

    fn test_nonce() -> [u8; 16] {
        loop {
            let mut nonce = [0_u8; 16];
            getrandom::fill(&mut nonce).expect("OS CSPRNG must be available in tests");
            if nonce.iter().any(|byte| *byte != 0) {
                return nonce;
            }
        }
    }

    fn store() -> SqliteSelfEvolutionApprovalNonceStore {
        let db = Connection::open_in_memory().unwrap();
        initialize(&db).unwrap();
        SqliteSelfEvolutionApprovalNonceStore { db }
    }

    #[test]
    fn approval_nonce_is_single_use_and_scoped_to_approver() {
        let mut store = store();
        let nonce = test_nonce();

        assert_eq!(store.claim_nonce_with_clock("admin-one", &nonce, 10_000, || Ok(1_000)), Ok(()));
        assert_eq!(
            store.claim_nonce_with_clock("admin-one", &nonce, 10_000, || Ok(1_001)),
            Err(ApprovalNonceStoreError::AlreadyConsumed)
        );
        assert_eq!(store.claim_nonce_with_clock("admin-two", &nonce, 10_000, || Ok(1_001)), Ok(()));
    }

    #[test]
    fn expired_nonce_can_be_compacted_before_a_new_claim() {
        let mut store = store();
        let nonce = test_nonce();

        assert_eq!(store.claim_nonce_with_clock("admin-one", &nonce, 2_000, || Ok(1_000)), Ok(()));
        assert_eq!(store.claim_nonce_with_clock("admin-one", &nonce, 3_000, || Ok(2_000)), Ok(()));
    }

    #[test]
    fn approval_nonce_survives_database_reopen() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("ujani-approval-nonce-{unique}.sqlite3"));
        let nonce = test_nonce();

        {
            let db = Connection::open(&path).unwrap();
            initialize(&db).unwrap();
            let mut store = SqliteSelfEvolutionApprovalNonceStore { db };
            assert_eq!(
                store.claim_nonce_with_clock("admin-persistent", &nonce, 10_000, || Ok(1_000)),
                Ok(())
            );
        }

        {
            let db = Connection::open(&path).unwrap();
            initialize(&db).unwrap();
            let mut store = SqliteSelfEvolutionApprovalNonceStore { db };
            assert_eq!(
                store.claim_nonce_with_clock("admin-persistent", &nonce, 10_000, || Ok(1_001)),
                Err(ApprovalNonceStoreError::AlreadyConsumed)
            );
        }

        fs::remove_file(path).unwrap();
    }

    #[test]
    fn concurrent_connections_cannot_consume_the_same_approval_twice() {
        use std::sync::{Arc, Barrier};
        use std::thread;

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("ujani-approval-race-{unique}.sqlite3"));
        let barrier = Arc::new(Barrier::new(2));
        let mut workers = Vec::new();
        let nonce = test_nonce();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as u64;
        let expires_at = now + 60_000;

        // Initialize schema once before the race. Schema initialization itself is
        // not the operation under test and may contend on Windows SQLite locks.
        let setup = Connection::open(&path).unwrap();
        setup.busy_timeout(std::time::Duration::from_secs(3)).unwrap();
        initialize(&setup).unwrap();
        drop(setup);

        for _ in 0..2 {
            let path = path.clone();
            let barrier = Arc::clone(&barrier);
            workers.push(thread::spawn(move || {
                let db = Connection::open(path).unwrap();
                db.busy_timeout(std::time::Duration::from_secs(3)).unwrap();
                let mut store = SqliteSelfEvolutionApprovalNonceStore { db };
                barrier.wait();
                store.claim_nonce("admin-race", &nonce, expires_at)
            }));
        }

        let results: Vec<_> = workers.into_iter().map(|worker| worker.join().unwrap()).collect();
        assert_eq!(results.iter().filter(|result| result.is_ok()).count(), 1);
        assert_eq!(
            results
                .iter()
                .filter(|result| **result == Err(ApprovalNonceStoreError::AlreadyConsumed))
                .count(),
            1
        );

        fs::remove_file(path).unwrap();
    }

 
    #[test]
    fn expiry_clock_is_sampled_after_the_immediate_transaction_lock() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("ujani-approval-clock-{unique}.sqlite3"));
        let db = Connection::open(&path).unwrap();
        initialize(&db).unwrap();
        let mut store = SqliteSelfEvolutionApprovalNonceStore { db };
        let observer_path = path.clone();
        let nonce = test_nonce();

        let result = store.claim_nonce_with_clock("admin-clock", &nonce, 2_000, || {
            let mut observer = Connection::open(observer_path).unwrap();
            observer.busy_timeout(std::time::Duration::ZERO).unwrap();
            let competing_lock =
                observer.transaction_with_behavior(TransactionBehavior::Immediate);
            assert!(
                competing_lock.is_err(),
                "the nonce clock must be sampled only after the IMMEDIATE write lock is held"
            );
            Ok(2_000)
        });

        assert_eq!(result, Err(ApprovalNonceStoreError::Expired));
        drop(store);
        fs::remove_file(path).unwrap();
    }

    #[test]
    fn invalid_nonce_records_are_rejected() {
        let mut store = store();
        let mut zero_nonce = test_nonce();
        zero_nonce.fill(u8::MIN);
        let nonce = test_nonce();
        assert_eq!(
            store.claim_nonce_with_clock("admin-one", &zero_nonce, 10_000, || Ok(1_000)),
            Err(ApprovalNonceStoreError::InvalidRecord)
        );
        assert_eq!(
            store.claim_nonce_with_clock("../admin", &nonce, 10_000, || Ok(1_000)),
            Err(ApprovalNonceStoreError::InvalidRecord)
        );
        assert_eq!(
            store.claim_nonce_with_clock("admin-one", &nonce, 1_000, || Ok(1_000)),
            Err(ApprovalNonceStoreError::Expired)
        );
    }
}

#[cfg(test)]
mod read_only_security_command_tests {
    use super::*;
    use std::path::PathBuf;

    fn unique_path(label: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after Unix epoch")
            .as_nanos();
        std::env::temp_dir().join(format!("ujani-{label}-{nonce}"))
    }

    #[test]
    fn read_only_security_store_lookup_does_not_create_missing_parent_or_database() {
        let parent = unique_path("security-read-only-missing");
        let path = parent.join("security-state.sqlite3");

        assert!(open_existing_read_only_at_path(&path).unwrap().is_none());
        assert!(!parent.exists(), "a read-only query must not create the app-data directory");
        assert!(!path.exists(), "a read-only query must not create the security database");
    }

    #[cfg(unix)]
    #[test]
    fn read_only_security_store_rejects_a_symlinked_database_path() {
        use std::os::unix::fs::symlink;

        let parent = unique_path("security-read-only-symlink");
        fs::create_dir_all(&parent).unwrap();
        let target = parent.join("real-security-state.sqlite3");
        drop(Connection::open(&target).unwrap());
        let link = parent.join("security-state.sqlite3");
        symlink(&target, &link).unwrap();

        assert!(
            open_existing_read_only_at_path(&link).is_err(),
            "a read-only security database path must not follow a symlink"
        );

        fs::remove_dir_all(parent).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn read_only_security_store_resolves_parent_directory_aliases_without_following_database_symlinks() {
        use std::os::unix::fs::symlink;

        let parent = unique_path("security-read-only-parent-real");
        let alias = unique_path("security-read-only-parent-alias");
        fs::create_dir_all(&parent).unwrap();
        symlink(&parent, &alias).unwrap();

        let real_path = parent.join("security-state.sqlite3");
        let alias_path = alias.join("security-state.sqlite3");
        {
            let db = Connection::open(&real_path).unwrap();
            initialize(&db).unwrap();
        }

        let db = open_existing_read_only_at_path(&alias_path)
            .expect("a parent-directory alias should resolve")
            .expect("the existing database should be opened read-only");
        let table_count: i64 = db.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert!(table_count > 0, "the existing schema should remain readable");
        assert!(db.execute(
            "UPDATE cloud_budget_settings SET daily_limit_tokens=400000 WHERE id=1",
            [],
        ).is_err(), "the resolved connection must remain read-only");
        drop(db);

        fs::remove_file(&alias).unwrap();
        fs::remove_dir_all(&parent).unwrap();
    }

    #[test]
    fn read_only_security_store_lookup_does_not_initialize_an_existing_empty_file() {
        let parent = unique_path("security-read-only-empty");
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join("security-state.sqlite3");
        drop(Connection::open(&path).unwrap());

        let db = open_existing_read_only_at_path(&path)
            .unwrap()
            .expect("existing database file should be opened read-only");
        let table_count: i64 = db.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table'",
            [],
            |row| row.get(0),
        ).unwrap();
        assert_eq!(table_count, 0, "read-only opening must not apply schema initialization");
        assert!(verify_receipts_db_with_archive(&db, None).is_err(),
            "an existing but uninitialised/corrupt store must fail closed, not be treated as empty");
        drop(db);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn missing_security_store_receipt_views_are_empty_and_genesis_valid_without_archives() {
        let archive_dir = unique_path("security-archive-missing");
        let status = empty_receipt_ledger_status(&archive_dir).unwrap();
        assert_eq!(status.entries, 0);
        assert!(status.valid);
        assert_eq!(status.head_sha256, GENESIS_HASH);
        assert!(!archive_dir.exists());
    }

    #[test]
    fn missing_security_database_with_orphaned_archive_data_fails_closed() {
        let archive_dir = unique_path("security-archive-orphaned");
        fs::create_dir_all(&archive_dir).unwrap();
        fs::write(archive_dir.join("receipts-orphan.jsonl"), b"{}\\n").unwrap();

        assert!(empty_receipt_ledger_status(&archive_dir)
            .unwrap_err()
            .contains("without its security database index"));
        fs::remove_dir_all(archive_dir).unwrap();
    }

    #[test]
    fn missing_security_store_budget_view_uses_defaults_without_persisting_them() {
        let status = cloud_budget_status_from_db(None, 20_000).unwrap();
        assert_eq!(status.utc_day, 20_000);
        assert_eq!(status.reserved_tokens, 0);
        assert_eq!(status.daily_limit_tokens, 250_000);
        assert_eq!(status.remaining_tokens, 250_000);
    }

    #[test]
    fn existing_security_store_budget_view_is_read_only() {
        let parent = unique_path("security-budget-read-only");
        fs::create_dir_all(&parent).unwrap();
        let path = parent.join("security-state.sqlite3");
        {
            let db = Connection::open(&path).unwrap();
            initialize(&db).unwrap();
            db.execute(
                "INSERT INTO cloud_budget(utc_day,reserved_tokens) VALUES(?1,?2)",
                params![20_000_i64, 12_000_i64],
            ).unwrap();
            db.execute(
                "UPDATE cloud_budget_settings SET daily_limit_tokens=300000 WHERE id=1",
                [],
            ).unwrap();
        }

        let db = open_existing_read_only_at_path(&path).unwrap().unwrap();
        let status = cloud_budget_status_from_db(Some(&db), 20_000).unwrap();
        assert_eq!(status.reserved_tokens, 12_000);
        assert_eq!(status.daily_limit_tokens, 300_000);
        assert_eq!(status.remaining_tokens, 288_000);
        assert!(db.execute(
            "UPDATE cloud_budget_settings SET daily_limit_tokens=400000 WHERE id=1",
            [],
        ).is_err(), "the command's read-only connection must reject writes");
        drop(db);
        fs::remove_dir_all(parent).unwrap();
    }
}
