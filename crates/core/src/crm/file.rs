//! The file the CRM is kept in: opened, encrypted, upgraded, and one process at a time while it
//! is replaced.
//!
//! * SQLCipher encrypts and authenticates every page, so indexes and search work and a page
//!   changed outside the app is refused.
//! * The key is made from this device's data key in the keychain (`vault`).
//! * Whoever has the file open holds a shared lock. Replacing the file needs the lock alone.

use super::kernel::fold;
use super::old;
use super::schema;
use crate::vault;
use anyhow::{bail, ensure, Context, Result};
use rusqlite::{functions::FunctionFlags, Connection, ErrorCode, TransactionBehavior};
use std::fs::{File, TryLockError};
use std::path::Path;
use std::time::{Duration, Instant};

pub const FILE: &str = "crm.db";
const LOCK: &str = "crm.lock";
/// How long to wait for another window or the assistant.
const PATIENCE: Duration = Duration::from_secs(10);

/// An open database. The lock is dropped after the connection.
pub struct Open {
    pub db: Connection,
    _lock: File,
}

pub fn open(dir: &Path) -> Result<Open> {
    if old::is_old(&dir.join(FILE))? {
        let _alone = lock(dir, true)?;
        // Another window may have moved it while this one waited.
        if old::is_old(&dir.join(FILE))? {
            old::move_over(dir)?;
        }
    }
    let _lock = lock(dir, false)?;
    let path = dir.join(FILE);
    let mut db = keyed(&path)?;
    #[cfg(unix)]
    std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    upgrade(&mut db)?;
    Ok(Open { db, _lock })
}

pub(super) fn lock(dir: &Path, alone: bool) -> Result<File> {
    let f = File::options().create(true).truncate(false).write(true).open(dir.join(LOCK)).context("Could not open the CRM data")?;
    let start = Instant::now();
    loop {
        match if alone { f.try_lock() } else { f.try_lock_shared() } {
            Ok(()) => return Ok(f),
            Err(TryLockError::WouldBlock) if start.elapsed() < PATIENCE => std::thread::sleep(Duration::from_millis(20)),
            Err(TryLockError::WouldBlock) => bail!("The CRM data is in use. Close other SwytchFlow windows and try again."),
            Err(TryLockError::Error(e)) => return Err(e).context("Could not open the CRM data"),
        }
    }
}

/// Open with the current key, or with one that was replaced since the file was made.
fn keyed(path: &Path) -> Result<Connection> {
    if let Some(db) = with_key(path, &vault::database_key()?)? {
        return settle(db);
    }
    for key in vault::retired_database_keys()? {
        if let Some(db) = with_key(path, &key)? {
            return settle(db);
        }
    }
    bail!("The CRM data can't be opened on this device, or was changed outside the app")
}

/// None when the key does not fit.
pub(super) fn with_key(path: &Path, key: &str) -> Result<Option<Connection>> {
    let db = connect(path)?;
    // A key that does not fit is an answer here, not something to print on the terminal.
    db.pragma_update(None, "cipher_log_level", "NONE")?;
    db.pragma_update(None, "key", key)?;
    match db.query_row("SELECT count(*) FROM sqlite_schema", [], |_| Ok(())) {
        Ok(()) => Ok(Some(db)),
        Err(e) if e.sqlite_error_code() == Some(ErrorCode::NotADatabase) => Ok(None),
        Err(e) => Err(e).context("Could not open the CRM data"),
    }
}

/// A new, empty file with the current key and tables.
pub(super) fn create(path: &Path) -> Result<Connection> {
    let mut db = keyed(path)?;
    upgrade(&mut db)?;
    Ok(db)
}

fn connect(path: &Path) -> Result<Connection> {
    let db = Connection::open(path).context("Could not open the CRM data")?;
    db.busy_timeout(PATIENCE)?;
    Ok(db)
}

fn settle(db: Connection) -> Result<Connection> {
    // Full sync per commit: a crash loses nothing that was reported as saved. Temporary tables stay
    // in memory, because SQLite would write them unencrypted.
    db.execute_batch("PRAGMA synchronous = FULL; PRAGMA secure_delete = ON; PRAGMA foreign_keys = ON; PRAGMA temp_store = MEMORY; PRAGMA trusted_schema = OFF;")?;
    db.set_prepared_statement_cache_capacity(64);
    let flags = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC | FunctionFlags::SQLITE_INNOCUOUS;
    db.create_scalar_function("fold", 1, flags, |c| Ok(c.get::<Option<String>>(0)?.map(|t| fold(&t))))?;
    db.create_scalar_function("digits", 1, flags, |c| Ok(c.get::<Option<String>>(0)?.map(|t| t.chars().filter(char::is_ascii_digit).collect::<String>())))?;
    Ok(db)
}

pub(super) fn version(db: &Connection) -> Result<i64> {
    Ok(db.query_row("PRAGMA user_version", [], |r| r.get(0))?)
}

/// Bring the tables to this version in one transaction: all steps or none.
fn upgrade(db: &mut Connection) -> Result<()> {
    if version(db)? == schema::VERSION {
        return Ok(());
    }
    let t = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let now = version(&t)?;
    ensure!(now <= schema::VERSION, "This CRM data was saved by a newer SwytchFlow. Update the app to open it.");
    for step in schema::steps(now) {
        t.execute_batch(step)?;
    }
    t.pragma_update(None, "user_version", schema::VERSION)?;
    t.commit()?;
    Ok(())
}
