//! Offline business workspace.
use rusqlite::Connection;
use std::{io, path::Path};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn require(ok: bool) -> Result<()> {
    if !ok {
        return Err(io::Error::other("Invalid input, missing workspace or stale revision").into());
    }
    Ok(())
}
fn valid(s: &str) -> bool {
    !s.is_empty() && s.trim()==s && s.len()<=160 && !s.chars().any(|c|c.is_control()||matches!(c,'\u{200b}'..='\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2060}'..='\u{206f}'|'\u{feff}'))
}
/// One trusted local OS account per database. No network sessions.
pub struct Store(Connection);
pub struct Workspace<'a>(&'a Connection, i64);
impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let db = Connection::open(path)?;
        db.execute_batch("PRAGMA foreign_keys=ON;
 BEGIN IMMEDIATE;
 CREATE TABLE IF NOT EXISTS workspaces(id INTEGER PRIMARY KEY,name TEXT UNIQUE NOT NULL,revision INTEGER NOT NULL DEFAULT 1);
 CREATE TABLE IF NOT EXISTS brands(ws INTEGER REFERENCES workspaces NOT NULL,name TEXT NOT NULL,email TEXT NOT NULL,address TEXT NOT NULL,alias TEXT NOT NULL,PRIMARY KEY(ws,name),UNIQUE(ws,alias));
 CREATE TABLE IF NOT EXISTS selection(ws INTEGER PRIMARY KEY REFERENCES workspaces,name TEXT NOT NULL,FOREIGN KEY(ws,name) REFERENCES brands(ws,name));
 COMMIT;")?;
        Ok(Self(db))
    }
    pub fn workspace(&self, name: &str) -> Result<Workspace<'_>> {
        require(valid(name))?;
        let id = self
            .0
            .query_row("SELECT id FROM workspaces WHERE name=?", [name], |r| {
                r.get(0)
            })?;
        Ok(Workspace(&self.0, id))
    }
}
#[test]
fn unknown_scope_fails() {
    let db = Store::open(":memory:").unwrap();
    assert!(db.workspace("missing").is_err());
    assert!(!valid("A\u{202e}B"));
}
impl Workspace<'_> {
    pub fn revision(&self) -> Result<i64> {
        Ok(self.0.query_row(
            "SELECT revision FROM workspaces WHERE id=?",
            [self.1],
            |r| r.get(0),
        )?)
    }
}
