//! People, the companies they work for, and notes about them.

use super::fields::{self, Values};
use super::filter::{Column, Kind};
use super::kernel::{day, fold, line, prose, By, ListQuery, Page};
use super::store::{get, page, record, rows, Crm, Listing, Step};
use crate::files::new_id;
use anyhow::{bail, ensure, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

/// Whom the law sees. In the UK a sole trader counts as an individual, also with a business address.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Legal {
    #[default]
    #[serde(rename = "")]
    Unknown,
    Individual,
    Company,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConsentState {
    #[default]
    #[serde(rename = "")]
    Unknown,
    Given,
    Refused,
}

/// Whether they agreed to marketing, how we know, and since when (`YYYY-MM-DD`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Consent {
    pub state: ConsentState,
    pub source: String,
    pub day: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub name: String,
    /// The main address: mail goes here.
    pub email: String,
    pub more_emails: Vec<String>,
    pub phone: String,
    pub more_phones: Vec<String>,
    pub company_id: Option<String>,
    /// What they do at the company.
    pub role: String,
    pub legal: Legal,
    /// Where they came from: a form, a referral, a call.
    pub source: String,
    pub tags: Vec<String>,
    /// They asked not to be contacted. No draft to them can be made or sent.
    pub do_not_contact: bool,
    pub consent: Consent,
    pub fields: Values,
    pub created: String,
    pub updated: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub name: String,
    /// `example.com`
    pub domain: String,
    pub address: String,
    pub phone: String,
    /// Two letters, `GB`.
    pub country: String,
    /// GSTIN, VAT number or EIN, as written.
    pub tax_id: String,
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
    /// The main address. Choosing one of `more_emails` swaps the two.
    pub email: Option<String>,
    pub more_emails: Option<Vec<String>>,
    pub phone: Option<String>,
    pub more_phones: Option<Vec<String>>,
    /// The company's name. A new name makes a company, an empty one removes the link.
    pub company: Option<String>,
    pub role: Option<String>,
    pub legal: Option<Legal>,
    pub source: Option<String>,
    pub tags: Option<Vec<String>>,
    pub do_not_contact: Option<bool>,
    pub consent: Option<Consent>,
    pub fields: Option<Values>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanyInput {
    pub name: Option<String>,
    pub domain: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub country: Option<String>,
    pub tax_id: Option<String>,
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
    /// The last call, meeting, note or sent message, or else when they were added.
    pub last_touch: String,
}

/// A company as lists show it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyRow {
    #[serde(flatten)]
    pub company: Company,
    pub people: i64,
    pub open_deals: i64,
}

const LIST: Listing = Listing {
    extra: ", (SELECT name FROM companies k WHERE k.id = r.company_id) AS company,
 (SELECT count(*) FROM deals d JOIN stages s ON s.id = d.stage WHERE d.contact_id = r.id AND s.outcome = 'open') AS open_deals,
 (SELECT t.title FROM tasks t WHERE t.contact_id = r.id AND t.done = 0 ORDER BY t.due = '', t.due LIMIT 1) AS next_task,
 (SELECT t.due FROM tasks t WHERE t.contact_id = r.id AND t.done = 0 ORDER BY t.due = '', t.due LIMIT 1) AS next_due,
 max(r.created, coalesce((SELECT max(a.at) FROM activities a WHERE a.contact_id = r.id), ''), coalesce((SELECT max(o.created) FROM notes o WHERE o.contact_id = r.id), ''),
  coalesce((SELECT max(m.updated) FROM drafts m WHERE m.contact_id = r.id AND m.state = 'sent'), '')) AS last_touch",
    text: "contact_text",
    sorts: &[("name", "fold(r.name)"), ("updated", "r.updated")],
    columns: CONTACT,
};

/// Names without a table are the extra columns above.
const CONTACT: &[Column] = &[
    ("name", Kind::Text, "r.name"), ("email", Kind::Text, "r.email"), ("phone", Kind::Text, "r.phone"), ("role", Kind::Text, "r.role"), ("company", Kind::Text, "company"),
    ("place", Kind::Text, "(SELECT k.address || ' ' || k.country FROM companies k WHERE k.id = r.company_id)"),
    ("source", Kind::Text, "r.source"), ("tags", Kind::Tags, "r.tags"), ("legal", Kind::Text, "r.legal"), ("consent", Kind::Text, "json_extract(r.consent, '$.state')"),
    ("do_not_contact", Kind::Text, "CASE r.do_not_contact WHEN 1 THEN 'yes' ELSE 'no' END"), ("open_deals", Kind::Number, "open_deals"), ("next_task", Kind::Text, "next_task"),
    ("next_due", Kind::Day, "next_due"), ("last_touch", Kind::Day, "last_touch"), ("created", Kind::Day, "r.created"), ("updated", Kind::Day, "r.updated"),
];

const COMPANIES: Listing = Listing {
    extra: ", (SELECT count(*) FROM contacts c WHERE c.company_id = r.id) AS people,
 (SELECT count(*) FROM contacts c CROSS JOIN deals d ON d.contact_id = c.id JOIN stages s ON s.id = d.stage WHERE c.company_id = r.id AND s.outcome = 'open') AS open_deals",
    text: "company_text",
    sorts: &[("name", "fold(r.name)")],
    columns: COMPANY,
};

const COMPANY: &[Column] = &[
    ("name", Kind::Text, "r.name"), ("domain", Kind::Text, "r.domain"), ("phone", Kind::Text, "r.phone"), ("address", Kind::Text, "r.address"), ("country", Kind::Text, "r.country"),
    ("tax_id", Kind::Text, "r.tax_id"), ("people", Kind::Number, "people"), ("open_deals", Kind::Number, "open_deals"), ("created", Kind::Day, "r.created"),
];

/// What a list of this kind can be filtered by.
pub(super) fn columns(on: &str) -> Option<&'static [Column]> {
    match on {
        "contact" => Some(CONTACT),
        "company" => Some(COMPANY),
        _ => None,
    }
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

/// `https://www.Example.com/about` and `example.com` are both `example.com`.
fn domain(text: &str) -> Result<String> {
    let t = line("The website", text, 253)?.to_lowercase();
    if t.is_empty() {
        return Ok(t);
    }
    let whole = if t.contains("://") { t } else { format!("https://{t}") };
    let host = url::Url::parse(&whole).ok().and_then(|u| u.domain().map(|h| h.trim_start_matches("www.").to_owned()));
    let host = host.filter(|h| h.contains('.') && !h.ends_with('.'));
    anyhow::Context::context(host, "Write the website like example.com.")
}

/// The main one and the others, each once. `main` may be new, one of the others, or left as it is.
fn main_first(main: &mut String, more: &mut Vec<String>, typed: Option<String>, others: Option<Vec<String>>) -> Result<()> {
    let was = main.clone();
    if let Some(v) = others {
        *more = v;
    }
    if let Some(v) = typed {
        // The old main one keeps a place only when the two swap: typing a new one replaces it.
        if v != was && more.contains(&v) && !was.is_empty() {
            more.push(was);
        }
        *main = v;
    }
    let mut seen = std::collections::BTreeSet::from([main.clone(), String::new()]);
    more.retain(|m| seen.insert(m.clone()));
    if main.is_empty() && !more.is_empty() {
        *main = more.remove(0);
    }
    ensure!(more.len() <= 10, "At most 10 more.");
    Ok(())
}

pub(super) fn phone(text: &str) -> Result<String> {
    let t = line("The phone number", text, 32)?;
    let digits = t.bytes().filter(u8::is_ascii_digit).count();
    ensure!(t.is_empty() || ((6..=15).contains(&digits) && t.bytes().all(|b| b.is_ascii_digit() || b" +-().".contains(&b))), "That phone number does not look right.");
    Ok(t)
}

impl Contact {
    pub(super) fn new() -> Contact {
        let now = crate::audit::now();
        Contact { id: new_id(), name: String::new(), email: String::new(), more_emails: vec![], phone: String::new(), more_phones: vec![], company_id: None, role: String::new(), legal: Legal::Unknown, source: String::new(), tags: vec![], do_not_contact: false, consent: Consent::default(), fields: Values::new(), created: now.clone(), updated: now }
    }

    /// The company is resolved by the store, which knows the others.
    pub(super) fn set(&mut self, i: &ContactInput) -> Result<()> {
        if let Some(v) = &i.name {
            self.name = line("The name", v, 120)?;
        }
        let each = |v: &Option<Vec<String>>, check: fn(&str) -> Result<String>| v.as_ref().map(|v| v.iter().map(|t| check(t)).collect::<Result<Vec<_>>>()).transpose();
        main_first(&mut self.email, &mut self.more_emails, i.email.as_deref().map(email).transpose()?, each(&i.more_emails, email)?)?;
        main_first(&mut self.phone, &mut self.more_phones, i.phone.as_deref().map(phone).transpose()?, each(&i.more_phones, phone)?)?;
        self.legal = i.legal.unwrap_or(self.legal);
        if let Some(v) = &i.consent {
            let c = Consent { state: v.state, source: line("How they agreed", &v.source, 200)?, day: if v.day.trim().is_empty() { String::new() } else { day(&v.day)? } };
            ensure!(c.state != ConsentState::Given || !(c.source.is_empty() || c.day.is_empty()), "Write how and when they agreed.");
            self.consent = c;
        }
        if let Some(v) = &i.source {
            self.source = line("The source", v, 80)?;
        }
        if let Some(v) = &i.role {
            self.role = line("The role", v, 80)?;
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

/// The people at one company, by name.
pub(super) fn of_company(c: &Connection, id: &str, limit: usize) -> Result<Vec<Contact>> {
    rows(c, &format!("WHERE r.company_id = ?1 ORDER BY fold(r.name), +r.id LIMIT {limit}"), &[id.to_owned().into()])
}

/// One contact's notes, the newest first.
pub(super) fn notes(c: &Connection, id: &str, limit: usize) -> Result<Vec<Note>> {
    rows(c, &format!("WHERE r.contact_id = ?1 ORDER BY r.created DESC, r.id DESC LIMIT {limit}"), &[id.to_owned().into()])
}

pub(super) fn new_company() -> Company {
    Company { id: new_id(), name: String::new(), domain: String::new(), address: String::new(), phone: String::new(), country: String::new(), tax_id: String::new(), created: crate::audit::now() }
}

/// The id of the company with this name. A new name makes one, an empty one means none.
pub(super) fn company_named(t: &Connection, step: &mut Step, name: &str) -> Result<Option<String>> {
    let name = line("The company", name, 160)?;
    if name.is_empty() {
        return Ok(None);
    }
    if let Some(known) = rows::<Company>(t, "WHERE fold(r.name) = ?1 LIMIT 1", &[fold(&name).into()])?.pop() {
        return Ok(Some(known.id));
    }
    let new = Company { name, ..new_company() };
    step.put(None, &new)?;
    Ok(Some(new.id))
}

impl Company {
    fn set(&mut self, t: &Connection, i: &CompanyInput) -> Result<()> {
        self.details(i)?;
        let same = rows::<Company>(t, "WHERE fold(r.name) = ?1", &[fold(&self.name).into()])?;
        ensure!(!same.iter().any(|o| o.id != self.id), "There is already a company called {}.", self.name);
        Ok(())
    }

    pub(super) fn details(&mut self, i: &CompanyInput) -> Result<()> {
        if let Some(v) = &i.name {
            self.name = line("The company", v, 160)?;
        }
        ensure!(!self.name.is_empty(), "Enter a name.");
        if let Some(v) = &i.domain {
            self.domain = domain(v)?;
        }
        if let Some(v) = &i.address {
            self.address = prose("The address", v, 500)?;
        }
        if let Some(v) = &i.phone {
            self.phone = phone(v)?;
        }
        if let Some(v) = &i.country {
            self.country = line("The country", v, 2)?.to_uppercase();
            ensure!(self.country.is_empty() || (self.country.len() == 2 && self.country.bytes().all(|b| b.is_ascii_uppercase())), "Write the country as two letters, like IN, GB or US.");
        }
        if let Some(v) = &i.tax_id {
            self.tax_id = line("The tax number", v, 40)?;
        }
        Ok(())
    }
}

fn fill(t: &Connection, step: &mut Step, c: &mut Contact, i: &ContactInput) -> Result<()> {
    c.set(i)?;
    let typed = serde_json::to_string(&[&[c.email.clone()][..], &c.more_emails].concat())?;
    if let Some(other) = rows::<Contact>(t, "WHERE r.id = (SELECT contact FROM addresses WHERE email IN (SELECT value FROM json_each(?1)) AND contact <> ?2 LIMIT 1)", &[typed.into(), c.id.clone().into()])?.pop() {
        bail!("{} already has that email address.", other.name);
    }
    fields::fill(t, "contact", &mut c.fields, &i.fields)?;
    if let Some(name) = &i.company {
        c.company_id = company_named(t, step, name)?;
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
            let mut c = Contact::new();
            fill(t, step, &mut c, i)?;
            ensure!(by == By::Person || c.consent.state != ConsentState::Given, "Only a person can record that somebody agreed to marketing.");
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
            let kept = |was: &[String], is: &[String]| was.iter().all(|w| is.contains(w));
            let swapped = |was: &str, is: &str| !was.is_empty() && was != is;
            ensure!(by == By::Person || !(swapped(&old.email, &c.email) || swapped(&old.phone, &c.phone)) && kept(&old.more_emails, &c.more_emails) && kept(&old.more_phones, &c.more_phones), "Only a person can replace a saved email address or phone number.");
            // The assistant may write down a no. A yes, or taking back a no, needs a person.
            ensure!(by == By::Person || c.consent == old.consent || c.consent.state == ConsentState::Refused, "Only a person can record that somebody agreed to marketing.");
            if c != old {
                c.updated = crate::audit::now();
            }
            step.put(Some(&old), &c)?;
            Ok((format!("Changed {}", c.name), c))
        })
    }

    pub fn company(&self, id: &str) -> Result<Company> {
        get(self.db(), id)
    }

    pub fn companies(&self, q: &ListQuery) -> Result<Page<CompanyRow>> {
        page::<Company, _>(self.db(), &COMPANIES, q)
    }

    /// Naming a new company on a contact makes one too.
    pub fn add_company(&mut self, i: &CompanyInput) -> Result<Company> {
        self.change(By::Person, |t, step| {
            let mut c = new_company();
            c.set(t, i)?;
            step.put(None, &c)?;
            Ok((format!("Added {}", c.name), c))
        })
    }

    pub fn update_company(&mut self, id: &str, i: &CompanyInput) -> Result<Company> {
        self.change(By::Person, |t, step| {
            let old: Company = get(t, id)?;
            let mut c = old.clone();
            c.set(t, i)?;
            step.put(Some(&old), &c)?;
            Ok((format!("Changed {}", c.name), c))
        })
    }

    /// Remove a company. Its people stay, without a company.
    pub fn delete_company(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let c: Company = get(t, id)?;
            step.remove(t, "company", id)?;
            Ok((format!("Removed {}", c.name), ()))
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
