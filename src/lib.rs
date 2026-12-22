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
 CREATE TABLE IF NOT EXISTS layouts(ws INTEGER,brand TEXT,rev INTEGER,fields TEXT NOT NULL,PRIMARY KEY(ws,rev),FOREIGN KEY(ws,brand) REFERENCES brands(ws,name));
 CREATE TABLE IF NOT EXISTS decisions(ws INTEGER REFERENCES workspaces,digest TEXT,plan TEXT NOT NULL,approved INTEGER NOT NULL,at INTEGER NOT NULL,PRIMARY KEY(ws,digest));
 CREATE TABLE IF NOT EXISTS workspaces(id INTEGER PRIMARY KEY,name TEXT UNIQUE NOT NULL,revision INTEGER NOT NULL DEFAULT 1);
 CREATE TABLE IF NOT EXISTS desktop_session(slot INTEGER PRIMARY KEY CHECK(slot=1),ws INTEGER REFERENCES workspaces NOT NULL);
 CREATE TABLE IF NOT EXISTS contacts(ws INTEGER NOT NULL REFERENCES workspaces,name TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS brands(ws INTEGER REFERENCES workspaces NOT NULL,name TEXT NOT NULL,email TEXT NOT NULL,address TEXT NOT NULL,alias TEXT NOT NULL,PRIMARY KEY(ws,name),UNIQUE(ws,alias));
 CREATE TABLE IF NOT EXISTS selection(ws INTEGER PRIMARY KEY REFERENCES workspaces,name TEXT NOT NULL,FOREIGN KEY(ws,name) REFERENCES brands(ws,name));
 ")?;
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info('contacts') WHERE name='brand')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            db.execute_batch("ALTER TABLE contacts ADD COLUMN brand TEXT;")?;
        }
        db.execute_batch(
            "CREATE INDEX IF NOT EXISTS scoped_contacts ON contacts(ws,brand); COMMIT;",
        )?;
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
use rusqlite::params;
impl Store {
    pub fn setup(
        &mut self,
        name: &str,
        locale: &str,
        currency: &str,
        zone: &str,
        start: u16,
        end: u16,
    ) -> Result<()> {
        check_settings(name, locale, currency, zone, start, end)?;
        let tx = self.0.transaction()?;
        tx.execute_batch("CREATE TABLE IF NOT EXISTS preferences(ws INTEGER PRIMARY KEY REFERENCES workspaces,locale TEXT,currency TEXT,zone TEXT,start INTEGER,end INTEGER);")?;
        tx.execute(
            "INSERT INTO workspaces(name) VALUES(?) ON CONFLICT DO NOTHING",
            [name],
        )?;
        tx.execute("INSERT INTO preferences SELECT id,?2,?3,?4,?5,?6 FROM workspaces WHERE name=?1 ON CONFLICT DO NOTHING",params![name,locale,currency,zone,start,end])?;
        require(tx.query_row("SELECT EXISTS(SELECT 1 FROM preferences p JOIN workspaces w ON w.id=p.ws WHERE name=? AND locale=? AND currency=? AND zone=? AND start=? AND end=?)",params![name,locale,currency,zone,start,end],|r|r.get(0))?)?;
        tx.commit()?;
        Ok(())
    }
}
impl Workspace<'_> {
    pub fn settings(&self) -> Result<String> {
        Ok(self.0.query_row("SELECT printf('%s %s %s %02d:%02d-%02d:%02d',locale,currency,zone,start/60,start%60,end/60,end%60) FROM preferences WHERE ws=?",[self.1],|r|r.get(0))?)
    }
}
#[test]
fn setup_replay() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    for _ in 0..2 {
        db.setup("A", "hi-IN", "INR", "Asia/Kolkata", 540, 1080)?;
    }
    assert!(
        db.setup("A", "hi-IN", "USD", "Asia/Kolkata", 540, 1080)
            .is_err()
    );
    assert!(db.setup("B", "hi-IN", "INR", "UTC", 600, 500).is_err());
    Ok(())
}
impl Workspace<'_> {
    pub fn add_brand(&self, name: &str, email: &str, address: &str, alias: &str) -> Result<()> {
        Self::validate_brand(name, email, address, alias)?;
        self.0.execute(
            "INSERT INTO brands VALUES(?,?,?,?,?)",
            params![self.1, name, email, address, alias],
        )?;
        Ok(())
    }
    fn validate_brand(name: &str, email: &str, address: &str, alias: &str) -> Result<()> {
        require(
            [name, email, address, alias].into_iter().all(valid)
                && !email.contains(char::is_whitespace)
                && email.split_once('@').is_some_and(|(a, b)| {
                    !a.is_empty()
                        && !b.contains('@')
                        && b.contains('.')
                        && !b.starts_with('.')
                        && !b.ends_with('.')
                }),
        )
    }
    fn update_brand(
        &self,
        rev: i64,
        brand: &str,
        email: &str,
        address: &str,
        alias: &str,
    ) -> Result<()> {
        Self::validate_brand(brand, email, address, alias)?;
        let tx = self.0.unchecked_transaction()?;
        require(self.active()?.as_deref() == Some(brand))?;
        require(
            tx.execute(
                "UPDATE workspaces SET revision=revision+1 WHERE id=? AND revision=?",
                params![self.1, rev],
            )? == 1,
        )?;
        require(
            tx.execute(
                "UPDATE brands SET email=?,address=?,alias=? WHERE ws=? AND name=?",
                params![email, address, alias, self.1, brand],
            )? == 1,
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn select(&self, name: &str, revision: i64) -> Result<()> {
        let tx = self.0.unchecked_transaction()?;
        require(
            tx.execute(
                "UPDATE workspaces SET revision=revision+1 WHERE id=? AND revision=?",
                params![self.1, revision],
            )? == 1,
        )?;
        tx.execute(
            "INSERT INTO selection VALUES(?,?) ON CONFLICT(ws) DO UPDATE SET name=excluded.name",
            params![self.1, name],
        )?;
        tx.commit()?;
        Ok(())
    }
    pub fn active(&self) -> Result<Option<String>> {
        use rusqlite::OptionalExtension;
        Ok(self
            .0
            .query_row("SELECT name FROM selection WHERE ws=?", [self.1], |r| {
                r.get(0)
            })
            .optional()?)
    }
    pub fn review(&self) -> Result<Review<'_>> {
        let rev = self.revision()?;
        require(self.active()?.is_some())?;
        Ok(Review(self.1, rev, self.0))
    }
}
pub struct Review<'a>(i64, i64, &'a Connection);
impl Review<'_> {
    pub fn current(&self, w: &Workspace<'_>) -> Result<bool> {
        Ok(std::ptr::eq(self.2, w.0) && self.0 == w.1 && self.1 == w.revision()?)
    }
}
#[test]
fn stale_brand() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("A", "en-IN", "INR", "UTC", 1, 2)?;
    let w = db.workspace("A")?;
    assert!(w.review().is_err());
    for b in ["East", "West"] {
        w.add_brand(b, "a@example.org", "Studio", b)?;
    }
    w.select("East", 1)?;
    let review = w.review()?;
    assert!(review.current(&w)?);
    w.select("West", 2)?;
    assert!(!review.current(&w)?);
    assert!(w.select("East", 2).is_err());
    Ok(())
}
impl Workspace<'_> {
    pub fn preview(&self, profession: &str) -> Result<&'static str> {
        match profession {
            "editor" => Ok("Sample Studio · caption three clips"),
            "consultant" => Ok("Sample Client · draft discovery brief"),
            _ => Err(io::Error::other("Choose editor or consultant").into()),
        }
    }
    pub fn live_contacts(&self) -> Result<i64> {
        Ok(self
            .0
            .query_row("SELECT count(*) FROM contacts WHERE ws=?1 AND brand IS (SELECT name FROM selection WHERE ws=?1)", [self.1], |r| {
                r.get(0)
            })?)
    }
}
#[test]
fn preview_is_read_only() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("A", "en-IN", "INR", "UTC", 1, 2)?;
    let w = db.workspace("A")?;
    db.0.execute("INSERT INTO contacts(ws,name) VALUES(?,'Live')", [w.1])?;
    for p in ["editor", "consultant"] {
        w.preview(p)?;
        assert_eq!(w.live_contacts()?, 1);
    }
    Ok(())
}

fn check_settings(
    name: &str,
    locale: &str,
    currency: &str,
    zone: &str,
    start: u16,
    end: u16,
) -> Result<()> {
    require(
        valid(name)
            && matches!(locale, "en-IN" | "hi-IN" | "en-US")
            && matches!(currency, "INR" | "USD")
            && matches!(zone, "Asia/Kolkata" | "UTC" | "America/New_York")
            && start < end
            && end <= 1440,
    )
}
impl Workspace<'_> {
    pub fn edit(
        &self,
        revision: i64,
        locale: &str,
        currency: &str,
        zone: &str,
        start: u16,
        end: u16,
    ) -> Result<()> {
        check_settings("edit", locale, currency, zone, start, end)?;
        let tx = self.0.unchecked_transaction()?;
        require(
            tx.execute(
                "UPDATE workspaces SET revision=revision+1 WHERE id=? AND revision=?",
                params![self.1, revision],
            )? == 1,
        )?;
        require(
            tx.execute(
                "UPDATE preferences SET locale=?,currency=?,zone=?,start=?,end=? WHERE ws=?",
                params![locale, currency, zone, start, end, self.1],
            )? == 1,
        )?;
        tx.commit()?;
        Ok(())
    }
}
#[test]
fn edit_conflict() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("A", "en-IN", "INR", "UTC", 1, 2)?;
    let w = db.workspace("A")?;
    w.edit(1, "hi-IN", "USD", "UTC", 540, 1440)?;
    assert!(w.edit(1, "en-IN", "INR", "UTC", 1, 2).is_err());
    assert_eq!(w.settings()?, "hi-IN USD UTC 09:00-24:00");
    Ok(())
}
#[test]
fn same_label_separate_totals() -> Result<()> {
    let mut db = Store::open(":memory:")?;
    db.setup("A", "en-IN", "INR", "UTC", 1, 2)?;
    let w = db.workspace("A")?;
    for b in ["East", "West"] {
        w.add_brand(b, "demo@example.org", "Studio", b)?;
    }
    db.0.execute_batch("INSERT INTO contacts(ws,name,brand) VALUES(1,'Kim','East'),(1,'Kim','West'),(1,'Sam','West'),(1,'Legacy',NULL)")?;
    assert_eq!(w.live_contacts()?, 1);
    w.select("East", 1)?;
    assert_eq!(w.live_contacts()?, 1);
    w.select("West", 2)?;
    assert_eq!(w.live_contacts()?, 2);
    Ok(())
}
mod desk;
