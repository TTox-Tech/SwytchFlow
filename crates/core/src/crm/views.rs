//! What a whole screen shows, read in a few queries that agree with each other. The number of
//! queries never depends on how much is saved: `tests` counts them.

use super::kernel::By;
use super::outbox::{self, Draft, DraftRow};
use super::records::{self, notes, Company, Contact, Note};
use super::sales::{self, Deal, DealRow, PartRow};
use super::setup::{business, Business, Outcome};
use super::store::{find, get, words, Crm};
use super::work::{self, Task, TaskRow};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The numbers for the first screen. Money is kept apart by currency: adding rupees to dollars
/// would be a made-up number.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Summary {
    pub contacts: i64,
    pub companies: i64,
    pub open_deals: i64,
    pub open_value: BTreeMap<String, i64>,
    pub won_deals: i64,
    pub won_value: BTreeMap<String, i64>,
    pub open_tasks: i64,
    /// The sample data is still there.
    pub samples: bool,
    pub waiting_drafts: usize,
    /// Per stage: how many deals, and their value.
    pub stages: BTreeMap<String, (i64, BTreeMap<String, i64>)>,
}

/// What every screen needs, and the first one shows.
#[derive(Debug, Serialize)]
pub struct Home {
    pub business: Option<Business>,
    pub summary: Summary,
    /// The next 50 open tasks.
    pub tasks: Vec<TaskRow>,
    /// Every draft that waits for a person, with the contact's name.
    pub waiting: Vec<DraftRow>,
}

/// One contact with everything about them. Long lists are cut at 50.
#[derive(Debug, Serialize)]
pub struct ContactCard {
    pub contact: Contact,
    pub company: Option<Company>,
    pub deals: Vec<Deal>,
    /// Deals of others that they have a part in.
    pub parts: Vec<PartRow>,
    pub tasks: Vec<Task>,
    pub notes: Vec<Note>,
    pub drafts: Vec<Draft>,
}

/// One company, its people and their deals. Both lists are cut at 50; `people_count` is of all.
#[derive(Debug, Serialize)]
pub struct CompanyCard {
    pub company: Company,
    pub people: Vec<Contact>,
    pub people_count: i64,
    pub deals: Vec<DealRow>,
}

/// One deal with everything about it. Long lists are cut at 50.
#[derive(Debug, Serialize)]
pub struct DealCard {
    pub deal: Deal,
    pub contact: Contact,
    pub company: Option<Company>,
    /// Who else is on it.
    pub people: Vec<PartRow>,
    pub tasks: Vec<Task>,
    pub drafts: Vec<Draft>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Hit {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub detail: String,
    /// Whose task it is, so it can be opened.
    pub contact_id: Option<String>,
}

const CARD: usize = 50;

fn summary(c: &rusqlite::Connection, b: &Option<Business>, waiting: usize) -> Result<Summary> {
    let (contacts, companies, open_tasks, samples) = c.prepare_cached("SELECT (SELECT count(*) FROM contacts), (SELECT count(*) FROM companies), (SELECT count(*) FROM tasks WHERE done = 0), EXISTS (SELECT 1 FROM contacts WHERE id >= 'sample-' AND id < 'sample.')")?.query_row([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?;
    let mut s = Summary { contacts, companies, open_tasks, samples, waiting_drafts: waiting, ..Default::default() };
    for (stage, n, value) in sales::totals(c)? {
        let (count, sum) = match b.as_ref().map_or(Outcome::Open, |b| b.outcome(&stage)) {
            Outcome::Open => (&mut s.open_deals, &mut s.open_value),
            Outcome::Won => (&mut s.won_deals, &mut s.won_value),
            Outcome::Lost => continue,
        };
        *count += n;
        for (currency, v) in &value {
            let total = sum.entry(currency.clone()).or_default();
            *total = total.saturating_add(*v);
        }
        s.stages.insert(stage, (n, value));
    }
    Ok(s)
}

impl Crm {
    pub fn summary(&self) -> Result<Summary> {
        self.snapshot(|c| summary(c, &business(c)?, outbox::needs_person(c)?.len()))
    }

    pub fn home(&self) -> Result<Home> {
        self.snapshot(|c| {
            let (business, waiting) = (business(c)?, outbox::needs_person(c)?);
            Ok(Home { summary: summary(c, &business, waiting.len())?, business, tasks: work::open(c, CARD)?, waiting })
        })
    }

    pub fn contact_card(&self, id: &str) -> Result<ContactCard> {
        self.snapshot(|c| {
            let contact: Contact = get(c, id)?;
            Ok(ContactCard {
                company: contact.company_id.as_ref().map(|k| find(c, k)).transpose()?.flatten(),
                deals: sales::of_contact(c, id, CARD)?,
                parts: sales::parts_of(c, id, CARD)?,
                tasks: work::of_contact(c, id, CARD)?,
                notes: notes(c, id, CARD)?,
                drafts: outbox::of_contact(c, id, CARD)?,
                contact,
            })
        })
    }

    pub fn deal_card(&self, id: &str) -> Result<DealCard> {
        self.snapshot(|c| {
            let deal: Deal = get(c, id)?;
            let contact: Contact = get(c, &deal.contact_id)?;
            Ok(DealCard {
                company: contact.company_id.as_ref().map(|k| find(c, k)).transpose()?.flatten(),
                people: sales::people_on(c, id, CARD)?,
                tasks: work::of_deal(c, id, CARD)?,
                drafts: outbox::of_deal(c, id, CARD)?,
                deal,
                contact,
            })
        })
    }

    pub fn company_card(&self, id: &str) -> Result<CompanyCard> {
        self.snapshot(|c| {
            Ok(CompanyCard {
                company: get(c, id)?,
                people: records::of_company(c, id, CARD)?,
                people_count: c.prepare_cached("SELECT count(*) FROM contacts WHERE company_id = ?1")?.query_row([id], |r| r.get(0))?,
                deals: sales::of_company(c, id, CARD)?,
            })
        })
    }

    /// Records that contain every word of `query`, also when it is only the start of one:
    /// contacts, deals, tasks, then companies, at most `limit` of each kind.
    pub fn search(&self, query: &str, limit: usize) -> Result<Vec<Hit>> {
        let Some(words) = words(query) else { return Ok(vec![]) };
        let mut q = self.db().prepare_cached(
            "SELECT * FROM (SELECT 'contact', c.id, c.name, coalesce(k.name, ''), NULL FROM contacts c LEFT JOIN companies k ON k.id = c.company_id WHERE c.n IN (SELECT rowid FROM contact_text WHERE text MATCH ?1) ORDER BY fold(c.name), c.id LIMIT ?2)
             UNION ALL SELECT * FROM (SELECT 'deal', d.id, d.title, coalesce(c.name, ''), d.contact_id FROM deals d LEFT JOIN contacts c ON c.id = d.contact_id WHERE d.n IN (SELECT rowid FROM deal_text WHERE text MATCH ?1) ORDER BY d.updated DESC, d.id LIMIT ?2)
             UNION ALL SELECT * FROM (SELECT 'task', t.id, t.title, t.due, t.contact_id FROM tasks t WHERE t.n IN (SELECT rowid FROM task_text WHERE text MATCH ?1) ORDER BY t.done, t.due = '', t.due, t.id LIMIT ?2)
             UNION ALL SELECT * FROM (SELECT 'company', k.id, k.name, k.domain, NULL FROM companies k WHERE k.n IN (SELECT rowid FROM company_text WHERE text MATCH ?1) ORDER BY fold(k.name), k.id LIMIT ?2)",
        )?;
        let hits = q.query_map((words, limit as i64), |r| Ok(Hit { kind: r.get(0)?, id: r.get(1)?, title: r.get(2)?, detail: r.get(3)?, contact_id: r.get(4)? }))?;
        Ok(hits.collect::<rusqlite::Result<_>>()?)
    }

    /// Remove a contact with its deals, tasks, notes and drafts. Only the window calls this: the
    /// agent has no tool for it. Undo brings all of it back.
    pub fn delete_contact(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let c: Contact = get(t, id)?;
            outbox::idle(t, "contact_id", id)?;
            step.remove(t, "contact", id)?;
            Ok((format!("Removed {}", c.name), ()))
        })
    }

    /// Remove a deal. Its tasks, notes and drafts stay with the contact.
    pub fn delete_deal(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let d: Deal = get(t, id)?;
            outbox::idle(t, "deal_id", id)?;
            step.remove(t, "deal", id)?;
            Ok((format!("Removed {}", d.title), ()))
        })
    }
}
