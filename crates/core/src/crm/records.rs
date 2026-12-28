//! People, the companies they work for, and notes about them.

use super::fields::{self, Values};
use super::kernel::{fold, line, prose, By, ListQuery, Page};
use super::store::{get, page, record, rows, Crm, Listing, Step};
use crate::files::new_id;
use anyhow::{bail, ensure, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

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
    pub fields: Values,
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
pub struct Note {
    pub id: String,
    pub text: String,
    pub contact_id: String,
    pub deal_id: Option<String>,
    pub created: String,
}

record!(Contact, "contact");
record!(Company, "company");
record!(Note, "note");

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
    pub fields: Option<Values>,
}

/// A contact as lists show it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactRow {
    #[serde(flatten)]
    pub contact: Contact,
    pub company: Option<String>,
    pub open_deals: i64,
    /// The next open task: what, and by when.
    pub next_task: Option<String>,
    pub next_due: Option<String>,
}

const LIST: Listing = Listing {
    extra: ", (SELECT name FROM companies k WHERE k.id = r.company_id) AS company,
 (SELECT count(*) FROM deals d JOIN stages s ON s.id = d.stage WHERE d.contact_id = r.id AND s.outcome = 'open') AS open_deals,
 (SELECT t.title FROM tasks t WHERE t.contact_id = r.id AND t.done = 0 ORDER BY t.due = '', t.due LIMIT 1) AS next_task,
 (SELECT t.due FROM tasks t WHERE t.contact_id = r.id AND t.done = 0 ORDER BY t.due = '', t.due LIMIT 1) AS next_due",
    text: "contact_text",
    sorts: &[("name", "fold(r.name)"), ("updated", "r.updated")],
};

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

impl Contact {
    /// The company is resolved by the store, which knows the others.
    fn set(&mut self, i: &ContactInput) -> Result<()> {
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

/// One contact's notes, the newest first.
pub(super) fn notes(c: &Connection, id: &str, limit: usize) -> Result<Vec<Note>> {
    rows(c, &format!("WHERE r.contact_id = ?1 ORDER BY r.created DESC, r.id DESC LIMIT {limit}"), &[id.to_owned().into()])
}

fn fill(t: &Connection, step: &mut Step, c: &mut Contact, i: &ContactInput) -> Result<()> {
    let had = c.email.clone();
    c.set(i)?;
    if !c.email.is_empty() && c.email != had {
        if let Some(other) = rows::<Contact>(t, "WHERE r.email = ?1 AND r.email <> ''", &[c.email.clone().into()])?.into_iter().find(|o| o.id != c.id) {
            bail!("{} already has that email address.", other.name);
        }
    }
    fields::fill(t, "contact", &mut c.fields, &i.fields)?;
    if let Some(name) = &i.company {
        let name = line("The company", name, 160)?;
        c.company_id = if name.is_empty() {
            None
        } else if let Some(known) = rows::<Company>(t, "WHERE fold(r.name) = ?1 LIMIT 1", &[fold(&name).into()])?.pop() {
            Some(known.id)
        } else {
            let new = Company { id: new_id(), name, created: crate::audit::now() };
            step.put(None, &new)?;
            Some(new.id)
        };
    }
    Ok(())
}

impl Crm {
    pub fn contact(&self, id: &str) -> Result<Contact> {
        get(self.db(), id)
    }

    pub fn contacts(&self, q: &ListQuery) -> Result<Page<ContactRow>> {
        page::<Contact, _>(self.db(), &LIST, q)
    }

    pub fn notes(&self, contact_id: &str, limit: usize) -> Result<Vec<Note>> {
        notes(self.db(), contact_id, limit)
    }

    pub fn add_contact(&mut self, by: By, i: &ContactInput) -> Result<Contact> {
        self.change(by, |t, step| {
            let now = crate::audit::now();
            let mut c = Contact { id: new_id(), name: String::new(), email: String::new(), phone: String::new(), company_id: None, source: String::new(), tags: vec![], do_not_contact: false, fields: Values::new(), created: now.clone(), updated: now };
            fill(t, step, &mut c, i)?;
            step.put(None, &c)?;
            Ok((format!("Added {}", c.name), c))
        })
    }

    pub fn update_contact(&mut self, by: By, id: &str, i: &ContactInput) -> Result<Contact> {
        self.change(by, |t, step| {
            let old: Contact = get(t, id)?;
            // Asking not to be contacted is theirs to take back, so only a person may record that.
            ensure!(by == By::Person || !old.do_not_contact || i.do_not_contact != Some(false), "Only a person can allow contact again.");
            let mut c = old.clone();
            fill(t, step, &mut c, i)?;
            // A replaced address would send the next approved mail to somebody else.
            let swapped = |was: &str, is: &str| !was.is_empty() && was != is;
            ensure!(by == By::Person || !(swapped(&old.email, &c.email) || swapped(&old.phone, &c.phone)), "Only a person can replace a saved email address or phone number.");
            if c != old {
                c.updated = crate::audit::now();
            }
            step.put(Some(&old), &c)?;
            Ok((format!("Changed {}", c.name), c))
        })
    }

    pub fn add_note(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, text: &str) -> Result<Note> {
        self.change(by, |t, step| {
            let who: Contact = get(t, contact_id)?;
            let text = prose("The note", text, 8000)?;
            ensure!(!text.is_empty(), "Write something in the note.");
            let note = Note { id: new_id(), text, contact_id: who.id, deal_id: deal_id.map(str::to_owned), created: crate::audit::now() };
            if let Some(id) = deal_id {
                own_deal(t, id, &note.contact_id)?;
            }
            step.put(None, &note)?;
            Ok((format!("Wrote a note on {}", who.name), note))
        })
    }
}

/// The deal exists and is this contact's.
pub(super) fn own_deal(c: &Connection, deal: &str, contact: &str) -> Result<()> {
    let whose: Option<String> = rusqlite::OptionalExtension::optional(c.prepare_cached("SELECT contact_id FROM deals WHERE id = ?1")?.query_row([deal], |r| r.get(0)))?;
    ensure!(whose.is_some(), "There is no deal with that id.");
    ensure!(whose.as_deref() == Some(contact), "That deal belongs to another contact.");
    Ok(())
}
