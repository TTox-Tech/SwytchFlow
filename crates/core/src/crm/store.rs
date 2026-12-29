//! The one way to read and change records, and the history of every change.

use super::fields::Field;
use super::file::{open, Open};
use super::filter::{self, needs_fields};
use super::kernel::{By, ListQuery, Page, MAX_PAGE};
use super::schema::{rank, table, Col, Gone, Table, TABLES};
use anyhow::{bail, ensure, Context, Result};
use rusqlite::types::{Value as Sql, ValueRef};
use rusqlite::{params_from_iter, Connection, ErrorCode, OptionalExtension, Row, Transaction, TransactionBehavior};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::{hash_map::Entry, HashMap};
use std::path::Path;

pub struct Crm {
    pub(super) open: Open,
    pub(super) dir: std::path::PathBuf,
}

pub trait Record: Serialize + DeserializeOwned {
    const KIND: &'static str;
    fn id(&self) -> &str;
}

macro_rules! record {
    ($t:ty, $kind:literal) => {
        impl crate::crm::store::Record for $t {
            const KIND: &'static str = $kind;
            fn id(&self) -> &str {
                &self.id
            }
        }
    };
}
pub(super) use record;

/// One record as it was and as it is now. None means it did not exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub kind: String,
    pub id: String,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// One line of the history.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Event {
    pub seq: i64,
    pub at: String,
    pub by: By,
    pub what: String,
    /// Set when this entry took back an earlier one.
    pub undoes: Option<i64>,
    /// A later entry took this one back.
    pub undone: bool,
}

// ---------- records and rows

fn names(t: &Table, of: &str) -> String {
    t.cols.iter().map(|(c, _)| format!("{of}\"{c}\"")).collect::<Vec<_>>().join(", ")
}

fn blank(c: Col) -> Value {
    match c {
        Col::Text => "".into(),
        Col::Maybe | Col::Int | Col::Json => Value::Null,
        Col::Flag => false.into(),
        Col::List => json!([]),
        Col::Map => json!({}),
    }
}

/// A saved record in the shape records have now: history from an older version lacks columns that
/// were added since.
pub(super) fn fit(t: &Table, v: &Value) -> Value {
    Value::Object(t.cols.iter().map(|(name, c)| ((*name).to_owned(), v.get(*name).filter(|x| !x.is_null()).cloned().unwrap_or_else(|| blank(*c)))).collect())
}

fn to_sql(v: &Value) -> Result<Sql> {
    Ok(match v {
        Value::Null => Sql::Null,
        Value::Bool(b) => Sql::Integer((*b).into()),
        Value::Number(n) => Sql::Integer(n.as_i64().context("not a whole number")?),
        Value::String(s) => Sql::Text(s.clone()),
        other => Sql::Text(other.to_string()),
    })
}

fn from_sql(c: Col, v: ValueRef) -> Result<Value> {
    Ok(match (c, v) {
        (_, ValueRef::Null) => Value::Null,
        (Col::Flag, ValueRef::Integer(i)) => (i != 0).into(),
        (_, ValueRef::Integer(i)) => i.into(),
        (Col::List | Col::Map | Col::Json, ValueRef::Text(t)) => serde_json::from_slice(t)?,
        (_, ValueRef::Text(t)) => std::str::from_utf8(t)?.into(),
        _ => bail!("a column holds something unexpected"),
    })
}

/// The table's columns first, then whatever else the query selected, by its name.
fn read(t: &Table, r: &Row) -> Result<Value> {
    let mut m = Map::new();
    for (i, (name, c)) in t.cols.iter().enumerate() {
        m.insert((*name).to_owned(), from_sql(*c, r.get_ref(i)?)?);
    }
    for i in t.cols.len()..r.as_ref().column_count() {
        m.insert(r.as_ref().column_name(i)?.to_owned(), from_sql(Col::Maybe, r.get_ref(i)?)?);
    }
    Ok(Value::Object(m))
}

fn values(c: &Connection, t: &Table, extra: &str, rest: &str, args: &[Sql]) -> Result<Vec<Value>> {
    let mut q = c.prepare_cached(&format!("SELECT {}{extra} FROM {} r {rest}", names(t, "r."), t.name))?;
    let mut rows = q.query(params_from_iter(args))?;
    let mut out = vec![];
    while let Some(r) = rows.next()? {
        out.push(read(t, r)?);
    }
    Ok(out)
}

fn known(kind: &str) -> Result<&'static Table> {
    table(kind).with_context(|| format!("There is no kind of record called {kind}."))
}

fn one(c: &Connection, t: &Table, id: &str) -> Result<Option<Value>> {
    Ok(values(c, t, "", "WHERE r.id = ?1", &[id.to_owned().into()])?.pop())
}

/// Every record of one kind as it is saved, for a copy in an open format.
pub(super) fn every(c: &Connection, t: &Table) -> Result<Vec<Value>> {
    values(c, t, "", "ORDER BY r.id", &[])
}

/// A record as it is saved, for checking a copy.
pub(super) fn raw(c: &Connection, kind: &str, id: &str) -> Result<Option<Value>> {
    one(c, known(kind)?, id)
}

pub(super) fn write(c: &Connection, kind: &str, id: &str, now: Option<&Value>) -> Result<()> {
    let t = known(kind)?;
    let Some(v) = now else {
        c.prepare_cached(&format!("DELETE FROM {} WHERE id = ?1", t.name))?.execute([id])?;
        return Ok(());
    };
    let marks = (1..=t.cols.len()).map(|i| format!("?{i}")).collect::<Vec<_>>().join(", ");
    let set = t.cols.iter().map(|(c, _)| format!("\"{c}\" = excluded.\"{c}\"")).collect::<Vec<_>>().join(", ");
    let args = t.cols.iter().map(|(c, _)| to_sql(&v[*c])).collect::<Result<Vec<_>>>()?;
    c.prepare_cached(&format!("INSERT INTO {} ({}) VALUES ({marks}) ON CONFLICT (id) DO UPDATE SET {set}", t.name, names(t, "")))?.execute(params_from_iter(args))?;
    Ok(())
}

pub(super) fn save<T: Record>(c: &Connection, r: &T) -> Result<()> {
    write(c, T::KIND, r.id(), Some(&serde_json::to_value(r)?))
}

pub fn find<T: Record>(c: &Connection, id: &str) -> Result<Option<T>> {
    Ok(one(c, known(T::KIND)?, id)?.map(serde_json::from_value).transpose()?)
}

pub fn get<T: Record>(c: &Connection, id: &str) -> Result<T> {
    find(c, id)?.with_context(|| format!("There is no {} with that id.", T::KIND))
}

/// Records of one kind. `rest` is what follows the table (called `r`): WHERE, ORDER BY, LIMIT.
pub fn rows<T: Record>(c: &Connection, rest: &str, args: &[Sql]) -> Result<Vec<T>> {
    rows_with::<T, T>(c, "", rest, args)
}

/// The same with more columns, `, (SELECT …) AS name`, for a struct that has them.
pub fn rows_with<T: Record, R: DeserializeOwned>(c: &Connection, extra: &str, rest: &str, args: &[Sql]) -> Result<Vec<R>> {
    values(c, known(T::KIND)?, extra, rest, args)?.into_iter().map(|v| Ok(serde_json::from_value(v)?)).collect()
}

/// What a person typed, as a search: every word, also when it is only the start of one.
pub fn words(typed: &str) -> Option<String> {
    let words: Vec<String> = typed.split_whitespace().filter(|w| w.chars().any(char::is_alphanumeric)).take(12).map(|w| format!("\"{}\"*", w.replace('"', " "))).collect();
    (!words.is_empty()).then(|| words.join(" "))
}

/// How one kind of record is listed.
pub struct Listing {
    pub extra: &'static str,
    /// The search table of this kind.
    pub text: &'static str,
    /// Name and expression of each order, the usual one first. Each has an index with the id.
    pub sorts: &'static [(&'static str, &'static str)],
    /// What it can be filtered by, besides its custom fields.
    pub columns: &'static [filter::Column],
}

/// One page of a list. It starts after the last row of the page before, by that row's sort key and
/// id, so a page in the middle costs what the first one does.
///
/// Records without a value in a custom field come after the ones that have it.
pub fn page<T: Record, R: DeserializeOwned>(c: &Connection, l: &Listing, q: &ListQuery) -> Result<Page<R>> {
    let limit = if q.limit == 0 { 50 } else { q.limit.min(MAX_PAGE) };
    let (usual, usual_by) = l.sorts[0];
    let sort = if q.sort.is_empty() { usual } else { &q.sort };
    let built_in = l.sorts.iter().find(|(name, _)| *name == sort).map(|(_, by)| *by);
    ensure!(built_in.is_some() || find::<Field>(c, sort)?.is_some(), "This list can't be sorted like that.");
    let mut after: Option<(bool, Value, String)> = q.after.as_deref().map(serde_json::from_str).transpose().context("That page is gone. Open the list again.")?;
    let search = if q.search.trim().is_empty() { None } else { Some(words(&q.search).unwrap_or_else(|| "\"\"".into())) };
    let fields = if needs_fields(&q.filter, l.columns) { super::fields::all(c)?.into_iter().filter(|f| f.on == T::KIND).collect() } else { vec![] };
    let mut found: Vec<Value> = vec![];
    // Without a custom field there is only the second round, sorted by the built-in order.
    for by_field in [true, false] {
        if (by_field && built_in.is_some()) || found.len() > limit || (by_field && after.as_ref().is_some_and(|a| !a.0)) {
            continue;
        }
        let by = if by_field { "v.key" } else { built_in.unwrap_or(usual_by) };
        let down = q.descending && (by_field || built_in.is_some());
        let (way, than) = if down { ("DESC", "<") } else { ("ASC", ">") };
        let mut args: Vec<Sql> = vec![];
        let mut rest = String::new();
        if built_in.is_none() {
            args.push(sort.to_owned().into());
            rest += if by_field { "CROSS JOIN field_values v WHERE v.field = ?1 AND r.id = v.record" } else { "WHERE NOT EXISTS (SELECT 1 FROM field_values v WHERE v.record = r.id AND v.field = ?1)" };
        } else {
            rest += "WHERE true";
        }
        if let Some(s) = &search {
            args.push(s.clone().into());
            rest += &format!(" AND r.n IN (SELECT rowid FROM {} WHERE text MATCH ?{})", l.text, args.len());
        }
        if let Some(only) = filter::sql(&q.filter, l.columns, &fields, &mut args)? {
            rest += &format!(" AND {only}");
        }
        let id = if by_field { "v.record" } else { "r.id" };
        if let Some((_, key, last)) = after.take_if(|a| a.0 == by_field) {
            args.push(if let Some(f) = key.as_f64().filter(|_| !key.is_i64()) { Sql::Real(f) } else { to_sql(&key)? });
            args.push(last.into());
            rest += &format!(" AND ({by}, {id}) {than} (?{}, ?{})", args.len() - 1, args.len());
        }
        rest += &format!(" ORDER BY {by} {way}, {id} {way} LIMIT {}", limit + 1 - found.len());
        let extra = format!("{}, json_array(json({}), {by}, {id}) AS \"after\"", l.extra, if by_field { "'true'" } else { "'false'" });
        let got = if by_field { joined(c, known(T::KIND)?, &extra, &rest, &args)? } else { values(c, known(T::KIND)?, &extra, &rest, &args)? };
        found.extend(got);
    }
    let more = found.len() > limit;
    found.truncate(limit);
    let next = found.last().filter(|_| more).and_then(|v| v["after"].as_str().map(str::to_owned));
    Ok(Page { rows: found.into_iter().map(|v| Ok(serde_json::from_value(v)?)).collect::<Result<_>>()?, next })
}

/// `values`, but walking the sorted field values first and then each one's record.
fn joined(c: &Connection, t: &Table, extra: &str, rest: &str, args: &[Sql]) -> Result<Vec<Value>> {
    let rest = rest.strip_prefix("CROSS JOIN field_values v ").context("no field")?;
    let mut q = c.prepare_cached(&format!("SELECT {}{extra} FROM field_values v CROSS JOIN {} r {rest}", names(t, "r."), t.name))?;
    let mut rows = q.query(params_from_iter(args))?;
    let mut out = vec![];
    while let Some(r) = rows.next()? {
        out.push(read(t, r)?);
    }
    Ok(out)
}

// ---------- changes

/// What one step wants to do, before anything is written. A record appears once, as it was before
/// the step and as it should be after it.
#[derive(Default)]
pub struct Step {
    changes: Vec<Change>,
    /// Where each record is in `changes`: an import touches thousands.
    at: HashMap<(String, String), usize>,
}

impl Step {
    pub fn put<T: Record>(&mut self, before: Option<&T>, after: &T) -> Result<()> {
        let v = |r: &T| serde_json::to_value(r);
        self.note(T::KIND, after.id(), before.map(v).transpose()?, Some(v(after)?));
        Ok(())
    }

    fn note(&mut self, kind: &str, id: &str, before: Option<Value>, after: Option<Value>) {
        match self.at.entry((kind.into(), id.into())) {
            Entry::Occupied(at) => self.changes[*at.get()].after = after,
            Entry::Vacant(new) => {
                new.insert(self.changes.len());
                self.changes.push(Change { kind: kind.into(), id: id.into(), before, after });
            }
        }
    }

    fn noted(&self, kind: &str, id: &str) -> Option<&Change> {
        self.at.get(&(kind.to_owned(), id.to_owned())).map(|at| &self.changes[*at])
    }

    /// Make every record that points at `from` point at `to`.
    pub fn repoint(&mut self, t: &Connection, kind: &str, col: &str, from: &str, to: &str) -> Result<()> {
        for v in values(t, known(kind)?, "", &format!("WHERE r.\"{col}\" = ?1"), &[from.to_owned().into()])? {
            let id = v["id"].as_str().context("no id")?.to_owned();
            let mut now = v.clone();
            now[col] = to.into();
            self.note(kind, &id, Some(v), Some(now));
        }
        Ok(())
    }

    /// Everything that points at `from` points at `to`, and `from` is removed.
    pub fn absorb<T: Record>(&mut self, t: &Connection, from: &T, to: &T) -> Result<()> {
        for child in TABLES {
            for (col, _, _) in child.refs.iter().filter(|(_, kind, _)| *kind == T::KIND) {
                self.repoint(t, child.kind, col, from.id(), to.id())?;
            }
        }
        self.drop(from)
    }

    /// Remove one record that nothing points at.
    pub fn drop<T: Record>(&mut self, r: &T) -> Result<()> {
        self.note(T::KIND, r.id(), Some(serde_json::to_value(r)?), None);
        Ok(())
    }

    fn gone(&self, kind: &str, id: &str) -> bool {
        self.noted(kind, id).is_some_and(|c| c.after.is_none())
    }

    /// Remove a record. What belongs to it goes with it, and what only mentions it stays.
    pub fn remove(&mut self, t: &Connection, kind: &str, id: &str) -> Result<()> {
        let was = one(t, known(kind)?, id)?.with_context(|| format!("There is no {kind} with that id."))?;
        self.note(kind, id, Some(was), None);
        for child in TABLES {
            for (col, _, gone) in child.refs.iter().filter(|(_, to, _)| *to == kind) {
                for v in values(t, child, "", &format!("WHERE r.\"{col}\" = ?1"), &[id.to_owned().into()])? {
                    let theirs = v["id"].as_str().context("no id")?.to_owned();
                    if self.gone(child.kind, &theirs) {
                        continue;
                    }
                    if *gone == Gone::Take {
                        self.remove(t, child.kind, &theirs)?;
                        continue;
                    }
                    let mut cut = self.noted(child.kind, &theirs).and_then(|c| c.after.clone()).unwrap_or_else(|| v.clone());
                    cut[*col] = Value::Null;
                    self.note(child.kind, &theirs, Some(v), Some(cut));
                }
            }
        }
        Ok(())
    }
}

/// Removed records first, so what was unique about them is free, then the rest in table order.
fn apply(t: &Connection, changes: &[Change]) -> Result<()> {
    let mut order: Vec<&Change> = changes.iter().collect();
    order.sort_by_key(|c| (c.after.is_some(), rank(&c.kind)));
    for c in order {
        write(t, &c.kind, &c.id, c.after.as_ref())?;
    }
    Ok(())
}

fn log(t: &Connection, by: By, what: &str, changes: &[Change], undoes: Option<i64>) -> Result<()> {
    let text = |v: &Option<Value>| v.as_ref().map(Value::to_string);
    let who = serde_json::to_value(by)?;
    t.prepare_cached("INSERT INTO events (at, \"by\", what, undoes) VALUES (?1, ?2, ?3, ?4)")?.execute((crate::audit::now(), who.as_str(), what, undoes))?;
    let seq = t.last_insert_rowid();
    let mut q = t.prepare_cached("INSERT INTO changes (seq, n, kind, id, before, after) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")?;
    for (n, c) in changes.iter().enumerate() {
        q.execute((seq, n as i64, &c.kind, &c.id, text(&c.before), text(&c.after)))?;
    }
    Ok(())
}

/// The database refuses links to nothing and an address used twice. Say it so a person can act.
fn plain(e: anyhow::Error) -> anyhow::Error {
    let text = match e.downcast_ref::<rusqlite::Error>() {
        Some(s) if s.sqlite_error_code() == Some(ErrorCode::ConstraintViolation) => s.to_string(),
        _ => return e,
    };
    match text {
        t if t.contains("FOREIGN KEY") => e.context("Other records depend on this now. Change or undo those first."),
        t if t.contains("addresses.email") => e.context("Another contact has that email address now."),
        _ => e,
    }
}

impl Crm {
    pub fn open(dir: &Path) -> Result<Crm> {
        Ok(Crm { open: open(dir)?, dir: dir.to_owned() })
    }

    pub(super) fn db(&self) -> &Connection {
        &self.open.db
    }

    /// Read what a step needs and write what it decided in one transaction, so two writers can't
    /// both act on the same old record.
    pub(super) fn transaction<R>(&mut self, run: impl FnOnce(&Transaction) -> Result<R>) -> Result<R> {
        let t = self.open.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let r = run(&t).map_err(plain)?;
        t.commit().map_err(|e| plain(e.into()))?;
        Ok(r)
    }

    /// Several reads that agree with each other.
    pub(super) fn snapshot<R>(&self, run: impl FnOnce(&Connection) -> Result<R>) -> Result<R> {
        let t = self.db().unchecked_transaction()?;
        let r = run(&t)?;
        t.commit()?;
        Ok(r)
    }

    pub(super) fn change<R>(&mut self, by: By, run: impl FnOnce(&Transaction, &mut Step) -> Result<(String, R)>) -> Result<R> {
        self.transaction(|t| {
            let mut step = Step::default();
            let (what, r) = run(t, &mut step)?;
            step.changes.retain(|c| c.before != c.after);
            if !step.changes.is_empty() {
                apply(t, &step.changes)?;
                log(t, by, &what, &step.changes, None)?;
            }
            Ok(r)
        })
    }

    /// The newest `limit` entries, newest first.
    pub fn history(&self, limit: usize) -> Result<Vec<Event>> {
        let mut q = self.db().prepare_cached("SELECT seq, at, \"by\", what, undoes, EXISTS (SELECT 1 FROM events u WHERE u.undoes = e.seq) FROM events e ORDER BY seq DESC LIMIT ?1")?;
        let rows = q.query_map([limit as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))?;
        rows.map(|r| {
            let (seq, at, by, what, undoes, undone) = r?;
            Ok(Event { seq, at, by: serde_json::from_value(by.into())?, what, undoes, undone })
        })
        .collect()
    }

    /// Take back one change. Refused when something in it was changed again since: then undoing
    /// would silently throw away the later work.
    pub fn undo(&mut self, seq: i64) -> Result<String> {
        self.transaction(|t| {
            let what: Option<String> = t.query_row("SELECT what FROM events WHERE seq = ?1", [seq], |r| r.get(0)).optional()?;
            let what = format!("Undid: {}", what.context("That change is not in the history.")?);
            let mut q = t.prepare_cached("SELECT kind, id, before, after FROM changes WHERE seq = ?1 ORDER BY n")?;
            let saved = q.query_map([seq], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?, r.get::<_, Option<String>>(3)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
            ensure!(!saved.is_empty(), "This change was made by an older version and can't be undone.");
            let mut back = vec![];
            for (kind, id, before, after) in saved {
                let table = known(&kind)?;
                let v = |s: Option<String>| -> Result<Option<Value>> { Ok(s.map(|s| serde_json::from_str(&s)).transpose()?.map(|v| fit(table, &v))) };
                // Swapped on purpose: what it became is what it goes back from.
                let (before, after) = (v(after)?, v(before)?);
                ensure!(one(t, table, &id)?.map(|v| fit(table, &v)) == before, "This was changed again since. Undo the later change first.");
                back.push(Change { kind, id, before, after });
            }
            apply(t, &back)?;
            log(t, By::Person, &what, &back, Some(seq))?;
            Ok(what)
        })
    }
}
