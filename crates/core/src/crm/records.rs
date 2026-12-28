//! The records and the rules for what may be saved in them.

use super::{day, line, prose, Business, CURRENCIES};
use anyhow::{ensure, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::collections::BTreeMap;

pub(super) trait Record: Serialize + DeserializeOwned {
    const KIND: &'static str;
    fn id(&self) -> &str;
}

macro_rules! record {
    ($t:ty, $kind:literal) => {
        impl Record for $t {
            const KIND: &'static str = $kind;
            fn id(&self) -> &str {
                &self.id
            }
        }
    };
}
record!(Contact, "contact");
record!(Company, "company");
record!(Deal, "deal");
record!(Task, "task");
record!(Note, "note");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub company_id: Option<String>,
    /// Where they came from: a form, a referral, a call.
    pub source: String,
    pub tags: Vec<String>,
    /// They asked not to be contacted. No draft to them can be made or sent.
    pub do_not_contact: bool,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub name: String,
    pub created: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deal {
    pub id: String,
    pub title: String,
    pub contact_id: String,
    pub stage: String,
    /// In the smallest unit of `currency`. None when nobody knows it yet.
    pub amount: Option<i64>,
    pub currency: String,
    pub fields: BTreeMap<String, String>,
    pub created: String,
    pub updated: String,
    /// When it reached the stage it is in.
    pub stage_since: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    /// `YYYY-MM-DD`, or empty.
    pub due: String,
    pub done: bool,
    pub contact_id: Option<String>,
    pub deal_id: Option<String>,
    pub created: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    pub text: String,
    pub contact_id: String,
    pub deal_id: Option<String>,
    pub created: String,
}

/// What can be set on a contact. A field left out stays as it is.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContactInput {
    pub name: Option<String>,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// The company's name. A new name makes a company, an empty one removes the link.
    pub company: Option<String>,
    pub source: Option<String>,
    pub tags: Option<Vec<String>>,
    pub do_not_contact: Option<bool>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DealInput {
    pub title: Option<String>,
    pub contact_id: Option<String>,
    pub stage: Option<String>,
    /// As a person writes it: "50000", "1,250.50". Empty means not known.
    pub amount: Option<String>,
    pub currency: Option<String>,
    pub fields: Option<BTreeMap<String, String>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskInput {
    pub title: String,
    #[serde(default)]
    pub due: String,
    pub contact_id: Option<String>,
    pub deal_id: Option<String>,
}

/// An address we would dare to send to. Strict on purpose: a refused address is asked for again,
/// a wrong one gets somebody else's mail.
pub(super) fn email(text: &str) -> Result<String> {
    let t = line("The email", text, 254)?.to_lowercase();
    if t.is_empty() {
        return Ok(t);
    }
    let good = t.split_once('@').is_some_and(|(name, host)| {
        !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"._%+-'".contains(&b)) && !name.starts_with('.') && !name.ends_with('.') && !name.contains("..")
            && host.contains('.') && host.split('.').all(|p| !p.is_empty() && !p.starts_with('-') && !p.ends_with('-') && p.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
    });
    ensure!(good, "That email address does not look right.");
    Ok(t)
}

fn phone(text: &str) -> Result<String> {
    let t = line("The phone number", text, 32)?;
    let digits = t.bytes().filter(u8::is_ascii_digit).count();
    ensure!(t.is_empty() || ((6..=15).contains(&digits) && t.bytes().all(|b| b.is_ascii_digit() || b" +-().".contains(&b))), "That phone number does not look right.");
    Ok(t)
}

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

impl Contact {
    /// The company is resolved by the store, which knows the others.
    pub(super) fn set(&mut self, i: &ContactInput) -> Result<()> {
        if let Some(v) = &i.name {
            self.name = line("The name", v, 120)?;
        }
        if let Some(v) = &i.email {
            self.email = email(v)?;
        }
        if let Some(v) = &i.phone {
            self.phone = phone(v)?;
        }
        if let Some(v) = &i.source {
            self.source = line("The source", v, 80)?;
        }
        if let Some(v) = &i.tags {
            ensure!(v.len() <= 20, "At most 20 tags.");
            let mut tags = v.iter().map(|t| line("A tag", t, 40)).collect::<Result<Vec<_>>>()?;
            tags.retain(|t| !t.is_empty());
            tags.sort();
            tags.dedup();
            self.tags = tags;
        }
        if let Some(v) = i.do_not_contact {
            self.do_not_contact = v;
        }
        ensure!(!self.name.is_empty(), "Enter a name.");
        Ok(())
    }
}

impl Deal {
    pub(super) fn set(&mut self, i: &DealInput, b: &Business, now: &str) -> Result<()> {
        if let Some(v) = &i.title {
            self.title = line("The title", v, 160)?;
        }
        if let Some(v) = &i.stage {
            let stage = &b.find_stage(v)?.id;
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
        for (k, v) in i.fields.iter().flatten() {
            ensure!(b.fields.contains(k), "There is no field \"{}\" on a deal.", k.chars().take(60).collect::<String>());
            let v = line(k, v, 300)?;
            if v.is_empty() { self.fields.remove(k); } else { self.fields.insert(k.clone(), v); }
        }
        ensure!(!self.title.is_empty(), "Enter a title.");
        Ok(())
    }
}

impl Task {
    pub(super) fn new(id: String, i: &TaskInput, now: String) -> Result<Task> {
        let title = line("The task", &i.title, 200)?;
        ensure!(!title.is_empty(), "Enter what to do.");
        let due = if i.due.trim().is_empty() { String::new() } else { day(&i.due)? };
        Ok(Task { id, title, due, done: false, contact_id: i.contact_id.clone(), deal_id: i.deal_id.clone(), created: now })
    }
}

impl Note {
    pub(super) fn new(id: String, contact_id: &str, deal_id: Option<&str>, text: &str, now: String) -> Result<Note> {
        let text = prose("The note", text, 8000)?;
        ensure!(!text.is_empty(), "Write something in the note.");
        Ok(Note { id, text, contact_id: contact_id.into(), deal_id: deal_id.map(str::to_owned), created: now })
    }
}
