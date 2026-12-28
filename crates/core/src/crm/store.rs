//! Where the CRM is kept, and the one way to change it.

use super::records::Record;
use super::*;
use crate::files::new_id;
use crate::vault;
use anyhow::{bail, ensure, Context, Result};
use rusqlite::{params, Connection, OptionalExtension, Transaction, TransactionBehavior};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

pub const FILE: &str = "crm.db";
const BUSINESS: &str = "business";

pub struct Crm {
    db: Connection,
}

/// One record as it was and as it is now. None means it did not exist.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Change {
    pub kind: String,
    pub id: String,
    pub before: Option<Value>,
    pub after: Option<Value>,
}

/// One entry of the history.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    #[serde(default)]
    pub seq: i64,
    pub at: String,
    pub by: By,
    pub what: String,
    pub changes: Vec<Change>,
    /// Set when this entry took back an earlier one.
    pub undoes: Option<i64>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Hit {
    pub kind: &'static str,
    pub id: String,
    pub title: String,
    pub detail: String,
}

/// The numbers for the first screen. Money is kept apart by currency: adding rupees to dollars
/// would be a made-up number.
#[derive(Debug, Clone, Serialize)]
pub struct Summary {
    pub contacts: usize,
    pub open_deals: usize,
    pub open_value: BTreeMap<String, i64>,
    pub won_deals: usize,
    pub won_value: BTreeMap<String, i64>,
    pub open_tasks: usize,
    pub waiting_drafts: usize,
}

fn purpose(kind: &str, id: &str) -> String {
    format!("crm:{kind}:{id}")
}

fn read(c: &Connection, kind: &str, id: &str) -> Result<Option<Value>> {
    let row: Option<Vec<u8>> = c.query_row("SELECT data FROM records WHERE kind = ?1 AND id = ?2", params![kind, id], |r| r.get(0)).optional()?;
    row.map(|b| open_row(kind, id, &b)).transpose()
}

fn open_row(kind: &str, id: &str, sealed: &[u8]) -> Result<Value> {
    let plain = vault::unlock_for(&purpose(kind, id), sealed).with_context(|| format!("A saved {kind} can't be opened on this device, or was changed outside the app"))?;
    Ok(serde_json::from_slice(&plain)?)
}

pub(super) fn write(t: &Transaction, kind: &str, id: &str, now: Option<&Value>) -> Result<()> {
    match now {
        Some(v) => t.execute("INSERT OR REPLACE INTO records (kind, id, data) VALUES (?1, ?2, ?3)", params![kind, id, vault::lock_for(&purpose(kind, id), &serde_json::to_vec(v)?)?])?,
        None => t.execute("DELETE FROM records WHERE kind = ?1 AND id = ?2", params![kind, id])?,
    };
    Ok(())
}

/// What one step wants to do, before anything is written.
pub(super) struct Step {
    changes: Vec<Change>,
}

impl Step {
    fn put<T: Record>(&mut self, before: Option<&T>, after: Option<&T>) -> Result<()> {
        let id = after.or(before).context("nothing to change")?.id().to_owned();
        let v = |r: Option<&T>| r.map(serde_json::to_value).transpose();
        self.changes.push(Change { kind: T::KIND.into(), id, before: v(before)?, after: v(after)? });
        Ok(())
    }
}

impl Crm {
    pub fn open(dir: &Path) -> Result<Crm> {
        let path = dir.join(FILE);
        let db = Connection::open(&path).context("Could not open the CRM data")?;
        #[cfg(unix)]
        std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
        db.busy_timeout(std::time::Duration::from_secs(10))?;
        // Full sync per commit: a crash loses nothing that was reported as saved. secure_delete
        // overwrites removed rows, so an erased record does not stay behind in the file.
        db.execute_batch(
            "PRAGMA synchronous = FULL;
             PRAGMA secure_delete = ON;
             CREATE TABLE IF NOT EXISTS records (kind TEXT NOT NULL, id TEXT NOT NULL, data BLOB NOT NULL, PRIMARY KEY (kind, id)) WITHOUT ROWID;
             CREATE TABLE IF NOT EXISTS events (seq INTEGER PRIMARY KEY AUTOINCREMENT, data BLOB NOT NULL);",
        )?;
        let version: i64 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        ensure!(version <= 1, "This CRM data was saved by a newer SwytchFlow. Update the app to open it.");
        if version == 0 {
            db.execute_batch("PRAGMA user_version = 1;")?;
        }
        Ok(Crm { db })
    }

    /// Read what a step needs and write what it decided in one transaction, so two writers can't
    /// both act on the same old record.
    pub(super) fn transaction<R>(&mut self, run: impl FnOnce(&Transaction) -> Result<R>) -> Result<R> {
        let t = self.db.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let r = run(&t)?;
        t.commit()?;
        Ok(r)
    }

    fn change<R>(&mut self, by: By, run: impl FnOnce(&Transaction, &mut Step) -> Result<(String, R)>) -> Result<R> {
        self.transaction(|t| {
            let mut step = Step { changes: vec![] };
            let (what, r) = run(t, &mut step)?;
            step.changes.retain(|c| c.before != c.after);
            if !step.changes.is_empty() {
                for c in &step.changes {
                    write(t, &c.kind, &c.id, c.after.as_ref())?;
                }
                log(t, Event { seq: 0, at: crate::audit::now(), by, what, changes: step.changes, undoes: None })?;
            }
            Ok(r)
        })
    }

    pub(super) fn all<T: Record>(&self) -> Result<Vec<T>> {
        all(&self.db)
    }

    // ---- Business

    pub fn business(&self) -> Result<Option<Business>> {
        read(&self.db, BUSINESS, "main")?.map(serde_json::from_value).transpose().map_err(Into::into)
    }

    /// Set or change the kind of business. Deals in a stage the new template does not have go to
    /// its first stage of the same sort (open, won or lost), so no deal disappears from the board.
    pub fn set_business(&mut self, new: Business) -> Result<()> {
        self.change(By::Person, |t, step| {
            let old: Option<Business> = read(t, BUSINESS, "main")?.map(serde_json::from_value).transpose()?;
            if let Some(old) = &old {
                for deal in all::<Deal>(t)? {
                    if new.stage(&deal.stage).is_none() {
                        let outcome = old.outcome(&deal.stage);
                        let to = new.stages.iter().find(|s| s.outcome == outcome).context("no stage")?;
                        let mut moved = deal.clone();
                        moved.stage = to.id.clone();
                        step.put(Some(&deal), Some(&moved))?;
                    }
                }
            }
            let v = |b: &Business| serde_json::to_value(b);
            step.changes.push(Change { kind: BUSINESS.into(), id: "main".into(), before: old.as_ref().map(v).transpose()?, after: Some(v(&new)?) });
            Ok((format!("Set up {}", new.name), ()))
        })
    }

    // ---- Reading

    pub fn contacts(&self) -> Result<Vec<Contact>> {
        let mut v: Vec<Contact> = self.all()?;
        v.sort_by_cached_key(|c| c.name.to_lowercase());
        Ok(v)
    }

    pub fn companies(&self) -> Result<Vec<Company>> {
        let mut v: Vec<Company> = self.all()?;
        v.sort_by_cached_key(|c| c.name.to_lowercase());
        Ok(v)
    }

    pub fn deals(&self) -> Result<Vec<Deal>> {
        let mut v: Vec<Deal> = self.all()?;
        v.sort_by(|a, b| b.updated.cmp(&a.updated).then_with(|| a.id.cmp(&b.id)));
        Ok(v)
    }

    /// Open tasks first, the earliest due on top; tasks without a date come after dated ones.
    pub fn tasks(&self) -> Result<Vec<Task>> {
        let mut v: Vec<Task> = self.all()?;
        v.sort_by_cached_key(|t| (t.done, t.due.is_empty(), t.due.clone(), t.created.clone(), t.id.clone()));
        Ok(v)
    }

    pub fn notes(&self, contact_id: &str) -> Result<Vec<Note>> {
        let mut v: Vec<Note> = self.all()?;
        v.retain(|n| n.contact_id == contact_id);
        v.sort_by(|a, b| b.created.cmp(&a.created).then_with(|| b.id.cmp(&a.id)));
        Ok(v)
    }

    pub fn contact(&self, id: &str) -> Result<Contact> {
        get(&self.db, id)
    }

    pub fn deal(&self, id: &str) -> Result<Deal> {
        get(&self.db, id)
    }

    /// Records that contain every word of `query`, contacts first.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Hit>> {
        let words: Vec<String> = query.to_lowercase().split_whitespace().map(str::to_owned).collect();
        if words.is_empty() {
            return Ok(vec![]);
        }
        let has = |parts: &[&str]| {
            let text = parts.join(" ").to_lowercase();
            words.iter().all(|w| text.contains(w))
        };
        let companies: HashMap<String, String> = self.companies()?.into_iter().map(|c| (c.id, c.name)).collect();
        let contacts = self.contacts()?;
        let names: HashMap<&str, &str> = contacts.iter().map(|c| (c.id.as_str(), c.name.as_str())).collect();
        let mut hits = vec![];
        for c in &contacts {
            let company = c.company_id.as_ref().and_then(|id| companies.get(id)).map_or("", String::as_str);
            if has(&[&c.name, &c.email, &c.phone, company, &c.source, &c.tags.join(" ")]) {
                hits.push(Hit { kind: "contact", id: c.id.clone(), title: c.name.clone(), detail: company.into() });
            }
        }
        for d in self.deals()? {
            let who = names.get(d.contact_id.as_str()).copied().unwrap_or_default();
            let fields: Vec<&str> = d.fields.values().map(String::as_str).collect();
            if has(&[&d.title, who, &fields.join(" ")]) {
                hits.push(Hit { kind: "deal", id: d.id, title: d.title, detail: who.into() });
            }
        }
        for t in self.tasks()? {
            if has(&[&t.title]) {
                hits.push(Hit { kind: "task", id: t.id, title: t.title, detail: t.due });
            }
        }
        hits.truncate(limit);
        Ok(hits)
    }

    pub fn summary(&self) -> Result<Summary> {
        let business = self.business()?;
        let outcome = |d: &Deal| business.as_ref().map_or(Outcome::Open, |b| b.outcome(&d.stage));
        let deals = self.deals()?;
        let total = |o: Outcome| {
            let mut sum = BTreeMap::new();
            for d in deals.iter().filter(|d| outcome(d) == o) {
                if let Some(a) = d.amount {
                    let s: &mut i64 = sum.entry(d.currency.clone()).or_default();
                    *s = s.saturating_add(a);
                }
            }
            (deals.iter().filter(|d| outcome(d) == o).count(), sum)
        };
        let ((open_deals, open_value), (won_deals, won_value)) = (total(Outcome::Open), total(Outcome::Won));
        Ok(Summary {
            contacts: self.db.query_row("SELECT count(*) FROM records WHERE kind = 'contact'", [], |r| r.get::<_, i64>(0))? as usize,
            open_deals,
            open_value,
            won_deals,
            won_value,
            open_tasks: self.tasks()?.iter().filter(|t| !t.done).count(),
            waiting_drafts: self.drafts()?.iter().filter(|d| matches!(d.state, DraftState::Waiting | DraftState::Unknown)).count(),
        })
    }

    // ---- Writing

    pub fn add_contact(&mut self, by: By, i: &ContactInput) -> Result<Contact> {
        self.change(by, |t, step| {
            let now = crate::audit::now();
            let mut c = Contact { id: new_id(), name: String::new(), email: String::new(), phone: String::new(), company_id: None, source: String::new(), tags: vec![], do_not_contact: false, created: now.clone(), updated: now };
            fill_contact(t, step, &mut c, i)?;
            step.put(None, Some(&c))?;
            Ok((format!("Added {}", c.name), c))
        })
    }

    pub fn update_contact(&mut self, by: By, id: &str, i: &ContactInput) -> Result<Contact> {
        self.change(by, |t, step| {
            let old: Contact = get(t, id)?;
            // Asking not to be contacted is theirs to take back, so only a person may record that.
            ensure!(by == By::Person || !old.do_not_contact || i.do_not_contact != Some(false), "Only a person can allow contact again.");
            let mut c = old.clone();
            fill_contact(t, step, &mut c, i)?;
            // A replaced address would send the next approved mail to somebody else.
            let swapped = |was: &str, is: &str| !was.is_empty() && was != is;
            ensure!(by == By::Person || !(swapped(&old.email, &c.email) || swapped(&old.phone, &c.phone)), "Only a person can replace a saved email address or phone number.");
            if c != old {
                c.updated = crate::audit::now();
            }
            step.put(Some(&old), Some(&c))?;
            Ok((format!("Changed {}", c.name), c))
        })
    }

    pub fn add_deal(&mut self, by: By, i: &DealInput) -> Result<Deal> {
        self.change(by, |t, step| {
            let b = need_business(t)?;
            let who: Contact = get(t, i.contact_id.as_deref().context("Choose the contact this is for.")?)?;
            let now = crate::audit::now();
            let mut d = Deal { id: new_id(), title: String::new(), contact_id: who.id, stage: b.stages[0].id.clone(), amount: None, currency: b.currency.clone(), fields: Default::default(), created: now.clone(), updated: now.clone(), stage_since: now.clone() };
            d.set(i, &b, &now)?;
            step.put(None, Some(&d))?;
            Ok((format!("Added {} for {}", d.title, who.name), d))
        })
    }

    pub fn update_deal(&mut self, by: By, id: &str, i: &DealInput) -> Result<Deal> {
        self.change(by, |t, step| {
            let b = need_business(t)?;
            let old: Deal = get(t, id)?;
            let mut d = old.clone();
            let now = crate::audit::now();
            if let Some(who) = &i.contact_id {
                d.contact_id = get::<Contact>(t, who)?.id;
            }
            d.set(i, &b, &now)?;
            if d != old {
                d.updated = now;
            }
            step.put(Some(&old), Some(&d))?;
            let what = match b.stage(&d.stage) {
                Some(s) if d.stage != old.stage => format!("Moved {} to {}", d.title, s.name),
                _ => format!("Changed {}", d.title),
            };
            Ok((what, d))
        })
    }

    pub fn add_task(&mut self, by: By, i: &TaskInput) -> Result<Task> {
        self.change(by, |t, step| {
            let mut task = Task::new(new_id(), i, crate::audit::now())?;
            if let Some(id) = &i.deal_id {
                let deal: Deal = get(t, id)?;
                ensure!(task.contact_id.as_ref().is_none_or(|c| *c == deal.contact_id), "That deal belongs to another contact.");
                task.contact_id = Some(deal.contact_id);
            } else if let Some(id) = &i.contact_id {
                get::<Contact>(t, id)?;
            }
            step.put(None, Some(&task))?;
            Ok((format!("Added the task {}", task.title), task))
        })
    }

    pub fn finish_task(&mut self, by: By, id: &str, done: bool) -> Result<Task> {
        self.change(by, |t, step| {
            let old: Task = get(t, id)?;
            let task = Task { done, ..old.clone() };
            step.put(Some(&old), Some(&task))?;
            Ok((format!("{} {}", if done { "Finished" } else { "Reopened" }, task.title), task))
        })
    }

    pub fn add_note(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, text: &str) -> Result<Note> {
        self.change(by, |t, step| {
            let who: Contact = get(t, contact_id)?;
            if let Some(id) = deal_id {
                ensure!(get::<Deal>(t, id)?.contact_id == who.id, "That deal belongs to another contact.");
            }
            let note = Note::new(new_id(), &who.id, deal_id, text, crate::audit::now())?;
            step.put(None, Some(&note))?;
            Ok((format!("Wrote a note on {}", who.name), note))
        })
    }

    /// Remove a contact with its deals, tasks, notes and drafts. Only the window calls this: the agent has
    /// no tool for it. Undo brings all of it back.
    pub fn delete_contact(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let c: Contact = get(t, id)?;
            ensure!(!outbox::busy(t, id)?, "Something is being sent to {}. Wait until that is finished.", c.name);
            for d in all::<Deal>(t)?.iter().filter(|d| d.contact_id == id) {
                step.put(Some(d), None)?;
            }
            for x in all::<Task>(t)?.iter().filter(|x| x.contact_id.as_deref() == Some(id)) {
                step.put(Some(x), None)?;
            }
            for n in all::<Note>(t)?.iter().filter(|n| n.contact_id == id) {
                step.put(Some(n), None)?;
            }
            for d in all::<Draft>(t)?.iter().filter(|d| d.contact_id == id) {
                step.put(Some(d), None)?;
            }
            step.put(Some(&c), None)?;
            Ok((format!("Removed {}", c.name), ()))
        })
    }

    pub fn delete_deal(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let d: Deal = get(t, id)?;
            for x in all::<Task>(t)?.into_iter().filter(|x| x.deal_id.as_deref() == Some(id)) {
                step.put(Some(&x), Some(&Task { deal_id: None, ..x.clone() }))?;
            }
            for n in all::<Note>(t)?.into_iter().filter(|n| n.deal_id.as_deref() == Some(id)) {
                step.put(Some(&n), Some(&Note { deal_id: None, ..n.clone() }))?;
            }
            for x in all::<Draft>(t)?.into_iter().filter(|x| x.deal_id.as_deref() == Some(id)) {
                ensure!(x.state != DraftState::Sending, "Something is being sent for this deal. Wait until that is finished.");
                step.put(Some(&x), Some(&Draft { deal_id: None, ..x.clone() }))?;
            }
            step.put(Some(&d), None)?;
            Ok((format!("Removed {}", d.title), ()))
        })
    }

    // ---- History

    /// The newest `limit` entries, newest first.
    pub fn history(&self, limit: usize) -> Result<Vec<Event>> {
        let mut q = self.db.prepare("SELECT seq, data FROM events ORDER BY seq DESC LIMIT ?1")?;
        let rows = q.query_map([limit as i64], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        rows.into_iter().map(|(seq, b)| event(seq, &b)).collect()
    }

    /// Take back one change. Refused when something in it was changed again since: then undoing
    /// would silently throw away the later work.
    pub fn undo(&mut self, seq: i64) -> Result<String> {
        self.transaction(|t| {
            let data: Option<Vec<u8>> = t.query_row("SELECT data FROM events WHERE seq = ?1", [seq], |r| r.get(0)).optional()?;
            let e = event(seq, &data.context("That change is not in the history.")?)?;
            for c in &e.changes {
                ensure!(read(t, &c.kind, &c.id)? == c.after, "This was changed again since. Undo the later change first.");
            }
            let changes: Vec<Change> = e.changes.into_iter().map(|c| Change { before: c.after, after: c.before, ..c }).collect();
            for c in &changes {
                write(t, &c.kind, &c.id, c.after.as_ref())?;
            }
            whole(t, &changes)?;
            let what = format!("Undid: {}", e.what);
            log(t, Event { seq: 0, at: crate::audit::now(), by: By::Person, what: what.clone(), changes, undoes: Some(seq) })?;
            Ok(what)
        })
    }
}

/// After an undo the records must still fit together: taking back "added a contact" while a deal
/// points at them would leave a deal for nobody.
fn whole(t: &Transaction, changes: &[Change]) -> Result<()> {
    let mut known: HashMap<&str, HashSet<String>> = HashMap::new();
    let (contacts, deals, companies) = (all::<Contact>(t)?, all::<Deal>(t)?, all::<Company>(t)?);
    known.insert("contact_id", contacts.iter().map(|c| c.id.clone()).collect());
    known.insert("deal_id", deals.iter().map(|d| d.id.clone()).collect());
    known.insert("company_id", companies.into_iter().map(|c| c.id).collect());
    let mut q = t.prepare("SELECT kind, id, data FROM records")?;
    let rows = q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, Vec<u8>>(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    for (kind, id, sealed) in rows {
        let v = open_row(&kind, &id, &sealed)?;
        ensure!(known.iter().all(|(field, ids)| v[*field].as_str().is_none_or(|to| ids.contains(to))), "Other records depend on this now. Undo those first.");
    }
    let business: Option<Business> = read(t, BUSINESS, "main")?.map(serde_json::from_value).transpose()?;
    ensure!(deals.iter().all(|d| business.as_ref().is_some_and(|b| b.stage(&d.stage).is_some())), "The deal stages changed since. Undo that first.");
    for c in changes.iter().filter(|c| c.kind == Contact::KIND) {
        let Some(email) = c.after.as_ref().and_then(|v| v["email"].as_str()).filter(|e| !e.is_empty()) else { continue };
        ensure!(contacts.iter().filter(|o| o.email == email).count() == 1, "Another contact has that email address now.");
    }
    Ok(())
}

fn log(t: &Transaction, e: Event) -> Result<()> {
    // The number comes first, because the row is sealed to it.
    t.execute("INSERT INTO events (data) VALUES (x'')", [])?;
    let seq = t.last_insert_rowid();
    t.execute("UPDATE events SET data = ?1 WHERE seq = ?2", params![vault::lock_for(&purpose("event", &seq.to_string()), &serde_json::to_vec(&e)?)?, seq])?;
    Ok(())
}

fn event(seq: i64, sealed: &[u8]) -> Result<Event> {
    let mut e: Event = serde_json::from_value(open_row("event", &seq.to_string(), sealed)?)?;
    e.seq = seq;
    Ok(e)
}

pub(super) fn get<T: Record>(c: &Connection, id: &str) -> Result<T> {
    let v = read(c, T::KIND, id)?.with_context(|| format!("There is no {} with that id.", T::KIND))?;
    Ok(serde_json::from_value(v)?)
}

pub(super) fn all<T: Record>(c: &Connection) -> Result<Vec<T>> {
    let mut q = c.prepare("SELECT id, data FROM records WHERE kind = ?1")?;
    let rows = q.query_map([T::KIND], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
    rows.into_iter().map(|(id, b)| Ok(serde_json::from_value(open_row(T::KIND, &id, &b)?)?)).collect()
}

fn need_business(t: &Transaction) -> Result<Business> {
    let v = read(t, BUSINESS, "main")?.context("Set up your business first.")?;
    Ok(serde_json::from_value(v)?)
}

fn fill_contact(t: &Transaction, step: &mut Step, c: &mut Contact, i: &ContactInput) -> Result<()> {
    let had = c.email.clone();
    c.set(i)?;
    if !c.email.is_empty() && c.email != had {
        if let Some(other) = all::<Contact>(t)?.into_iter().find(|o| o.id != c.id && o.email == c.email) {
            bail!("{} already has that email address.", other.name);
        }
    }
    if let Some(name) = &i.company {
        let name = line("The company", name, 160)?;
        c.company_id = if name.is_empty() {
            None
        } else if let Some(known) = all::<Company>(t)?.into_iter().find(|k| k.name.to_lowercase() == name.to_lowercase()) {
            Some(known.id)
        } else {
            let new = Company { id: new_id(), name, created: crate::audit::now() };
            step.put(None, Some(&new))?;
            Some(new.id)
        };
    }
    Ok(())
}
