//! The first form of the file: plain SQLite in which every row was encrypted by itself. Nothing
//! writes it any more. This moves it over once.
//!
//! The new file is built beside the old one, checked, and only then put in its place. Until that
//! moment the old file is not touched, so a move that stops halfway starts again from nothing.

use super::file::{create, FILE};
use super::schema::{table, TABLES};
use super::setup::{slug, templates};
use super::store::{fit, raw, write};
use crate::vault;
use anyhow::{ensure, Context, Result};
use rusqlite::{Connection, TransactionBehavior};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

/// The untouched old file, kept after the move.
pub const BACKUP: &str = "crm-before-move.db";
const NEW: &str = "crm.db.new";

/// Plain SQLite starts with these words. An encrypted file starts with random bytes.
pub fn is_old(path: &Path) -> Result<bool> {
    let mut head = [0u8; 16];
    match std::fs::File::open(path) {
        Ok(mut f) => Ok(f.read_exact(&mut head).is_ok() && &head == b"SQLite format 3\0"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).context("Could not open the CRM data"),
    }
}

fn unlock(kind: &str, id: &str, sealed: &[u8]) -> Result<Value> {
    let plain = vault::unlock_for(&format!("crm:{kind}:{id}"), sealed).with_context(|| format!("A saved {kind} can't be opened on this device, or was changed outside the app"))?;
    Ok(serde_json::from_slice(&plain)?)
}

/// Call this holding the lock alone.
pub fn move_over(dir: &Path) -> Result<()> {
    let (from, to) = (dir.join(FILE), dir.join(NEW));
    let mut old = Connection::open(&from).context("Could not open the CRM data")?;
    // Taking the write lock also finishes whatever a crash left in the old file's journal.
    let t = old.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for leftover in [NEW, "crm.db.new-journal"] {
        crate::files::remove(&dir.join(leftover))?;
    }
    copy(&t, &to)?;
    crate::files::write(&dir.join(BACKUP), &std::fs::read(&from)?)?;
    drop(t);
    drop(old);
    std::fs::rename(&to, &from).context("Could not put the new CRM file in place")?;
    crate::applog::info("the CRM data was moved to the encrypted file");
    Ok(())
}

fn copy(old: &Connection, to: &Path) -> Result<()> {
    let mut records: BTreeMap<(String, String), Value> = BTreeMap::new();
    let mut q = old.prepare("SELECT kind, id, data FROM records")?;
    for row in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Vec<u8>>(2)?)))? {
        let (kind, id, sealed) = row?;
        let v = unlock(&kind, &id, &sealed)?;
        records.insert((kind, id), v);
    }
    let mut events: Vec<(i64, Value)> = vec![];
    let mut q = old.prepare("SELECT seq, data FROM events ORDER BY seq")?;
    for row in q.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)))? {
        let (seq, sealed) = row?;
        events.push((seq, unlock("event", &seq.to_string(), &sealed)?));
    }

    let business = records.remove(&("business".into(), "main".into()));
    let mut fields = Fields::of(business.as_ref());
    let mut new: Vec<(String, String, Value)> = vec![];
    if let Some(b) = &business {
        new.push(("business".into(), "main".into(), json!({"id": "main", "name": b["name"], "template": b["template"], "currency": b["currency"]})));
        new.push(("pipeline".into(), "main".into(), json!({"id": "main", "name": "Sales", "position": 0})));
        for (i, s) in b["stages"].as_array().into_iter().flatten().enumerate() {
            let id = s["id"].as_str().context("a stage has no id")?;
            new.push(("stage".into(), id.into(), json!({"id": id, "pipeline": "main", "name": s["name"], "outcome": s["outcome"], "position": i})));
        }
    }
    for ((kind, id), v) in records {
        let v = if kind == "deal" { fields.by_id(v) } else { v };
        new.push((kind, id, v));
    }
    for (_, e) in &mut events {
        // A change of the business had another shape, so its line stays but can't be undone.
        let whole = e["changes"].as_array().is_some_and(|c| c.iter().any(|c| c["kind"] == "business"));
        for c in e["changes"].as_array_mut().into_iter().flatten().filter(|c| c["kind"] == "deal") {
            for side in ["before", "after"] {
                if !c[side].is_null() {
                    c[side] = fields.by_id(c[side].take());
                }
            }
        }
        if whole {
            e["changes"] = json!([]);
        }
    }
    new.extend(fields.0.iter().map(|f| ("field".into(), f["id"].as_str().unwrap_or_default().into(), f.clone())));
    for (kind, _, v) in &mut new {
        *v = fit(table(kind).with_context(|| format!("The old CRM data has an unknown kind of record: {kind}"))?, v);
    }

    let mut db = create(to)?;
    let t = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    for one in TABLES {
        for (kind, id, v) in new.iter().filter(|r| r.0 == one.kind) {
            write(&t, kind, id, Some(v))?;
        }
    }
    for (seq, e) in &events {
        let text = |v: &Value| (!v.is_null()).then(|| v.to_string());
        t.prepare_cached("INSERT INTO events (seq, at, \"by\", what, undoes) VALUES (?1, ?2, ?3, ?4, ?5)")?.execute((seq, e["at"].as_str(), e["by"].as_str(), e["what"].as_str(), e["undoes"].as_i64()))?;
        for (n, c) in e["changes"].as_array().into_iter().flatten().enumerate() {
            t.prepare_cached("INSERT INTO changes (seq, n, kind, id, before, after) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?.execute((seq, n as i64, c["kind"].as_str(), c["id"].as_str(), text(&c["before"]), text(&c["after"])))?;
        }
    }
    t.commit().context("The old CRM data does not fit together")?;
    // Read everything back from the finished file before it replaces anything.
    for (kind, id, v) in &new {
        ensure!(raw(&db, kind, id)?.as_ref() == Some(v), "A saved {kind} did not arrive in the new file. The old one was kept.");
    }
    let n: i64 = db.query_row("SELECT count(*) FROM events", [], |r| r.get(0))?;
    ensure!(n as usize == events.len(), "The history did not arrive in the new file. The old one was kept.");
    db.close().map_err(|(_, e)| e)?;
    Ok(())
}

/// Old deals kept their extra values under the field's name.
struct Fields(Vec<Value>);

impl Fields {
    fn of(business: Option<&Value>) -> Fields {
        let mut f = Fields(vec![]);
        for name in business.and_then(|b| b["fields"].as_array()).into_iter().flatten().filter_map(Value::as_str) {
            f.id(name, false);
        }
        f
    }

    /// A name from a kind of business that was changed since becomes a removed field.
    fn id(&mut self, name: &str, removed: bool) -> String {
        if let Some(f) = self.0.iter().find(|f| f["name"] == name) {
            return f["id"].as_str().unwrap_or_default().into();
        }
        let from_template = templates().iter().flat_map(|t| t.fields).any(|n| *n == name);
        let id = if from_template { slug(name) } else { crate::files::new_id() };
        self.0.push(json!({"id": id, "on": "deal", "name": name, "kind": "text", "options": [], "position": self.0.len(), "removed": removed}));
        id
    }

    fn by_id(&mut self, mut deal: Value) -> Value {
        let by_name = deal["fields"].as_object().cloned().unwrap_or_default();
        deal["fields"] = by_name.into_iter().map(|(name, v)| (self.id(&name, true), v)).collect::<Map<_, _>>().into();
        deal
    }
}
