//! A copy of the CRM in one file, encrypted with a passphrase, that opens on any computer.
//!
//! Restoring never trusts the file: it may be damaged, from another version, or made by somebody
//! else. It is checked beside the current data, and that data is kept.

use super::file::{create, lock, replace, settle, upgrade, version, with_key, FILE};
use super::schema;
use super::store::Crm;
use crate::vault;
use anyhow::{ensure, Context, Result};
use rusqlite::Connection;
use std::path::Path;

/// The data that was there before a restore.
pub const BEFORE: &str = "crm-before-restore.db";
const IN: &str = "crm.db.restore";
const NEW: &str = "crm.db.new";
const SHORTEST: usize = 12;

/// Copy everything in `from` to a new file at `to`, encrypted with `key`.
fn copy(from: &Connection, to: &Path, key: &str) -> Result<()> {
    let to = to.to_str().context("The folder has a name this app can't use.")?;
    from.execute("ATTACH DATABASE ?1 AS copy KEY ?2", (to, key))?;
    let done = (|| -> Result<()> {
        // Inside one transaction, so a change made meanwhile is in the copy completely or not at all.
        from.execute_batch("BEGIN IMMEDIATE")?;
        from.query_row("SELECT sqlcipher_export('copy')", [], |_| Ok(()))?;
        from.execute_batch(&format!("PRAGMA copy.user_version = {}; COMMIT", version(from)?))?;
        Ok(())
    })();
    if done.is_err() && !from.is_autocommit() {
        from.execute_batch("ROLLBACK")?;
    }
    from.execute_batch("DETACH DATABASE copy")?;
    done
}

fn private(path: &Path) -> Result<()> {
    #[cfg(unix)]
    std::fs::set_permissions(path, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    std::fs::File::options().write(true).open(path)?.sync_all()?;
    Ok(())
}

/// The names and SQL of every table, index, view and trigger.
fn shape(db: &Connection) -> Result<Vec<(String, Option<String>)>> {
    let mut q = db.prepare("SELECT type || ' ' || name, sql FROM sqlite_schema ORDER BY 1")?;
    let all = q.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
    Ok(all.collect::<rusqlite::Result<_>>()?)
}

/// Open a backup and refuse it unless every page, link and table is as this app makes them.
fn checked(path: &Path, passphrase: &str) -> Result<Connection> {
    const DAMAGED: &str = "This backup is damaged. Use another one.";
    let db = with_key(path, passphrase)?.context("The passphrase does not fit, or this is not a SwytchFlow backup.")?;
    // First the pages themselves: this needs nothing from inside the file to be true.
    let bad = db.prepare("PRAGMA cipher_integrity_check")?.exists([]).context(DAMAGED)?;
    ensure!(!bad, DAMAGED);
    let mut db = settle(db)?;
    ensure!(version(&db)? >= schema::FIRST, "This is not a SwytchFlow backup.");
    upgrade(&mut db, None, schema::STEPS)?;
    // A trigger or view somebody added would run inside the app from then on.
    let mut own = settle(Connection::open_in_memory()?)?;
    upgrade(&mut own, None, schema::STEPS)?;
    ensure!(shape(&db)? == shape(&own)?, "This backup was changed outside the app.");
    let whole: String = db.query_row("PRAGMA integrity_check(1)", [], |r| r.get(0)).context(DAMAGED)?;
    ensure!(whole == "ok" && !db.prepare("PRAGMA foreign_key_check")?.exists([])?, DAMAGED);
    Ok(db)
}

impl Crm {
    /// Write a backup to `to`, which must not exist yet. The finished file is opened and checked
    /// before this returns.
    pub fn back_up(&self, to: &Path, passphrase: &str) -> Result<()> {
        ensure!(passphrase.chars().count() >= SHORTEST, "Use a passphrase of at least {SHORTEST} characters.");
        ensure!(!to.exists(), "There is already a file with that name.");
        let part = to.with_extension("part");
        crate::files::remove(&part)?;
        let done = copy(self.db(), &part, passphrase).and_then(|()| checked(&part, passphrase).map(drop)).and_then(|()| private(&part)).and_then(|()| Ok(std::fs::rename(&part, to)?));
        if done.is_err() {
            crate::files::remove(&part)?;
        }
        done.context("The backup could not be saved")
    }

    /// Put a backup in place of the current data, which is kept as `crm-before-restore.db`.
    ///
    /// Drafts that were waiting when the backup was made may have been sent since, so a person
    /// has to look at each one before it can go out.
    pub fn restore(dir: &Path, backup: &[u8], passphrase: &str) -> Result<()> {
        let _alone = lock(dir, true)?;
        let (theirs, new) = (dir.join(IN), dir.join(NEW));
        let clean = || [&theirs, &new].into_iter().try_for_each(|f| crate::files::remove(f));
        clean()?;
        let done = (|| {
            crate::files::write(&theirs, backup)?;
            let db = checked(&theirs, passphrase)?;
            db.execute("UPDATE drafts SET state = 'unknown', note = 'This came from a backup.' WHERE state IN ('waiting', 'sending')", [])?;
            copy(&db, &new, &vault::database_key()?)?;
            private(&new)?;
            // Open it the way the app will, before it replaces anything.
            create(&new)?.close().map_err(|(_, e)| e)?;
            replace(dir, &new, BEFORE)
        })();
        clean()?;
        if done.is_ok() {
            crate::applog::info(format!("the CRM data was restored from a backup; the data before it is in {BEFORE} beside {FILE}"));
        }
        done
    }
}
