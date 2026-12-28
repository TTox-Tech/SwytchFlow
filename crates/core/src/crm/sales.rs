//! Deals: what somebody may buy, for how much, and how far it got.

use super::fields::{self, Values};
use super::kernel::{line, By, ListQuery, Page, CURRENCIES};
use super::records::Contact;
use super::setup::{need_business, Business};
use super::store::{get, page, record, rows, rows_with, Crm, Listing};
use crate::files::new_id;
use anyhow::{ensure, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deal {
    pub id: String,
    pub title: String,
    pub contact_id: String,
    pub stage: String,
    /// In the smallest unit of `currency`. None when nobody knows it yet.
    pub amount: Option<i64>,
    pub currency: String,
    pub fields: Values,
    pub created: String,
    pub updated: String,
    /// When it reached the stage it is in.
    pub stage_since: String,
}
record!(Deal, "deal");

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DealInput {
    pub title: Option<String>,
    pub contact_id: Option<String>,
    pub stage: Option<String>,
    /// As a person writes it: "50000", "1,250.50". Empty means not known.
    pub amount: Option<String>,
    pub currency: Option<String>,
    pub fields: Option<Values>,
}

/// A deal as lists show it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DealRow {
    #[serde(flatten)]
    pub deal: Deal,
    pub contact: String,
}

/// One stage of the board: everything in it is counted, the newest are listed.
#[derive(Debug, Clone, Serialize)]
pub struct Column {
    pub stage: String,
    pub count: i64,
    pub value: BTreeMap<String, i64>,
    pub deals: Vec<DealRow>,
}

/// Somebody on a deal besides the contact it belongs to, and what they do there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub deal_id: String,
    pub contact_id: String,
    /// Decides, pays, signs.
    pub role: String,
}
record!(Part, "deal_person");

/// The same with the names a person reads.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartRow {
    #[serde(flatten)]
    pub part: Part,
    pub contact: String,
    pub deal: String,
}

const PART: &str = ", (SELECT name FROM contacts c WHERE c.id = r.contact_id) AS contact, (SELECT title FROM deals d WHERE d.id = r.deal_id) AS deal";

/// The deals of others that this contact has a part in.
pub(super) fn parts_of(c: &Connection, contact: &str, limit: usize) -> Result<Vec<PartRow>> {
    rows_with::<Part, _>(c, PART, &format!("WHERE r.contact_id = ?1 ORDER BY r.id LIMIT {limit}"), &[contact.to_owned().into()])
}

/// The newest deals of everybody at one company.
pub(super) fn of_company(c: &Connection, id: &str, limit: usize) -> Result<Vec<DealRow>> {
    rows_with::<Deal, _>(c, EXTRA, &format!("WHERE r.contact_id IN (SELECT id FROM contacts WHERE company_id = ?1) ORDER BY +r.updated DESC, +r.id LIMIT {limit}"), &[id.to_owned().into()])
}

const EXTRA: &str = ", (SELECT name FROM contacts c WHERE c.id = r.contact_id) AS contact";
const LIST: Listing = Listing { extra: EXTRA, text: "deal_text", sorts: &[("updated", "r.updated"), ("title", "fold(r.title)"), ("amount", "coalesce(r.amount, -1)")], columns: &[] };

/// "1,25,000.50" as 12500050. Grouping commas may be anywhere: India and the UK group differently.
pub(super) fn amount(text: &str) -> Result<Option<i64>> {
    let t: String = text.trim().chars().filter(|c| *c != ',' && !c.is_whitespace()).collect();
    if t.is_empty() {
        return Ok(None);
    }
    let (whole, part) = t.split_once('.').unwrap_or((&t, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    ensure!(!whole.is_empty() && whole.len() <= 13 && part.len() <= 2 && digits(whole) && digits(part), "Write the amount as a number, like 50000 or 1250.50.");
    Ok(Some(whole.parse::<i64>()? * 100 + format!("{part:0<2}").parse::<i64>()?))
}

impl Deal {
    fn set(&mut self, i: &DealInput, b: &Business, now: &str) -> Result<()> {
        if let Some(v) = &i.title {
            self.title = line("The title", v, 160)?;
        }
        if let Some(v) = &i.stage {
            let here = b.stage(&self.stage).map_or("", |s| s.pipeline.as_str());
            let stage = &b.find_stage(v, here)?.id;
            if *stage != self.stage {
                self.stage = stage.clone();
                self.stage_since = now.into();
            }
        }
        if let Some(v) = &i.amount {
            self.amount = amount(v)?;
        }
        if let Some(v) = &i.currency {
            ensure!(CURRENCIES.contains(&v.as_str()), "Choose INR, USD or GBP.");
            self.currency = v.clone();
        }
        ensure!(!self.title.is_empty(), "Enter a title.");
        Ok(())
    }
}

/// The newest deals of one contact.
pub(super) fn of_contact(c: &Connection, id: &str, limit: usize) -> Result<Vec<Deal>> {
    rows(c, &format!("WHERE r.contact_id = ?1 ORDER BY r.updated DESC LIMIT {limit}"), &[id.to_owned().into()])
}

/// A stage, how many deals it has, and their value per currency.
pub(super) type Total = (String, i64, BTreeMap<String, i64>);

/// How many deals, and what they are worth per currency, in each stage of each pipeline.
pub(super) fn totals(c: &Connection) -> Result<Vec<Total>> {
    let mut q = c.prepare_cached("SELECT s.id, d.currency, count(*), sum(d.amount) FROM stages s CROSS JOIN deals d ON d.stage = s.id GROUP BY s.id, d.currency")?;
    let mut out: Vec<(String, i64, BTreeMap<String, i64>)> = vec![];
    for row in q.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, Option<i64>>(3)?)))? {
        let (stage, currency, n, sum) = row?;
        if out.last().is_none_or(|l| l.0 != stage) {
            out.push((stage, 0, BTreeMap::new()));
        }
        let last = out.last_mut().context("no stage")?;
        last.1 += n;
        if let Some(sum) = sum {
            last.2.insert(currency, sum);
        }
    }
    Ok(out)
}

impl Crm {
    pub fn deal(&self, id: &str) -> Result<Deal> {
        get(self.db(), id)
    }

    /// Who else is on this deal.
    pub fn deal_people(&self, deal: &str) -> Result<Vec<PartRow>> {
        rows_with::<Part, _>(self.db(), PART, "WHERE r.deal_id = ?1 ORDER BY contact, r.id LIMIT 50", &[deal.to_owned().into()])
    }

    /// Put somebody on a deal, or change what they do there.
    pub fn link_person(&mut self, deal: &str, contact: &str, role: &str) -> Result<Part> {
        self.change(By::Person, |t, step| {
            let (d, who): (Deal, Contact) = (get(t, deal)?, get(t, contact)?);
            ensure!(d.contact_id != who.id, "{} is already the contact of this deal.", who.name);
            let old = rows::<Part>(t, "WHERE r.deal_id = ?1 AND r.contact_id = ?2", &[deal.to_owned().into(), contact.to_owned().into()])?.pop();
            let now = Part { id: old.as_ref().map_or_else(new_id, |o| o.id.clone()), deal_id: d.id, contact_id: who.id, role: line("The role", role, 80)? };
            step.put(old.as_ref(), &now)?;
            Ok((format!("Put {} on {}", who.name, d.title), now))
        })
    }

    pub fn unlink_person(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let p: Part = get(t, id)?;
            let (d, who): (Deal, Contact) = (get(t, &p.deal_id)?, get(t, &p.contact_id)?);
            step.drop(&p)?;
            Ok((format!("Took {} off {}", who.name, d.title), ()))
        })
    }

    pub fn deals(&self, q: &ListQuery) -> Result<Page<DealRow>> {
        // The usual order is the newest first.
        let newest = ListQuery { descending: q.descending || q.sort.is_empty(), ..q.clone() };
        page::<Deal, _>(self.db(), &LIST, &newest)
    }

    /// One pipeline as a board, with at most `limit` deals per stage.
    pub fn board(&self, pipeline: &str, limit: usize) -> Result<Vec<Column>> {
        self.snapshot(|c| {
            let b = need_business(c)?;
            let mut totals = totals(c)?;
            let top = format!(
                "WHERE r.id IN (SELECT t.id FROM stages s CROSS JOIN deals t ON t.id IN (SELECT id FROM deals x WHERE x.stage = s.id ORDER BY x.updated DESC, x.id DESC LIMIT {}) WHERE s.pipeline = ?1) ORDER BY r.updated DESC, r.id DESC",
                limit.min(super::kernel::MAX_PAGE)
            );
            let mut deals: Vec<DealRow> = rows_with::<Deal, _>(c, EXTRA, &top, &[pipeline.to_owned().into()])?;
            Ok(b.stages
                .iter()
                .filter(|s| s.pipeline == pipeline)
                .map(|s| {
                    let (count, value) = totals.iter_mut().find(|t| t.0 == s.id).map(|t| (t.1, std::mem::take(&mut t.2))).unwrap_or_default();
                    Column { stage: s.id.clone(), count, value, deals: deals.extract_if(.., |d| d.deal.stage == s.id).collect() }
                })
                .collect())
        })
    }

    /// The deals of one stage, the newest first, and how many there are.
    pub fn stage_deals(&self, stage: &str, limit: usize) -> Result<(Vec<Deal>, i64)> {
        let c = self.db();
        let n = c.prepare_cached("SELECT count(*) FROM deals WHERE stage = ?1")?.query_row([stage], |r| r.get(0))?;
        Ok((rows(c, &format!("WHERE r.stage = ?1 ORDER BY r.updated DESC, r.id DESC LIMIT {limit}"), &[stage.to_owned().into()])?, n))
    }

    pub fn add_deal(&mut self, by: By, i: &DealInput) -> Result<Deal> {
        self.change(by, |t, step| {
            let b = need_business(t)?;
            let who: Contact = get(t, i.contact_id.as_deref().context("Choose the contact this is for.")?)?;
            let now = crate::audit::now();
            let mut d = Deal { id: new_id(), title: String::new(), contact_id: who.id, stage: b.first_stage()?.id.clone(), amount: None, currency: b.currency.clone(), fields: Values::new(), created: now.clone(), updated: now.clone(), stage_since: now.clone() };
            d.set(i, &b, &now)?;
            fields::fill(t, "deal", &mut d.fields, &i.fields)?;
            step.put(None, &d)?;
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
                // The owner of a deal has no second part in it.
                for p in rows::<Part>(t, "WHERE r.deal_id = ?1 AND r.contact_id = ?2", &[id.to_owned().into(), who.clone().into()])? {
                    step.drop(&p)?;
                }
            }
            d.set(i, &b, &now)?;
            fields::fill(t, "deal", &mut d.fields, &i.fields)?;
            if d != old {
                d.updated = now;
            }
            step.put(Some(&old), &d)?;
            let what = match b.stage(&d.stage) {
                Some(s) if d.stage != old.stage => format!("Moved {} to {}", d.title, s.name),
                _ => format!("Changed {}", d.title),
            };
            Ok((what, d))
        })
    }
}
