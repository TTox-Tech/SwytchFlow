//! Many contacts at once: change them together, find the ones saved twice, and make two into one.

use super::fields::{self, Values};
use super::kernel::{line, By};
use super::outbox;
use super::records::{self, ConsentState, Contact, Legal};
use super::sales::Part;
use super::store::{get, rows, Crm};
use anyhow::{bail, ensure, Result};
use serde::{Deserialize, Serialize};

/// The most contacts one change may touch.
const MANY: usize = 1000;
/// How many groups of duplicates are shown at once, and how many people of one group.
const GROUPS: usize = 50;
const ALIKE: usize = 10;

/// What to change on every chosen contact. What is left out stays as it is.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Bulk {
    pub add_tags: Vec<String>,
    pub remove_tags: Vec<String>,
    pub source: Option<String>,
    /// The company's name. A new name makes one company for all of them.
    pub company: Option<String>,
    pub do_not_contact: Option<bool>,
    /// Custom fields to fill in. An empty value is left alone.
    pub fields: Values,
}

/// People who may be the same one.
#[derive(Debug, Clone, Serialize)]
pub struct Alike {
    /// `phone` or `name`: what they share.
    pub why: &'static str,
    pub contacts: Vec<Contact>,
}

fn ids(list: &[String]) -> Result<rusqlite::types::Value> {
    Ok(serde_json::to_string(list)?.into())
}

/// Both lists, each value once, without the main one.
fn both(main: &str, a: &Contact, b: &Contact, of: fn(&Contact) -> (&String, &Vec<String>)) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for v in [a, b].into_iter().flat_map(|c| std::iter::once(of(c).0).chain(of(c).1)) {
        if !v.is_empty() && v != main && !out.contains(v) {
            out.push(v.clone());
        }
    }
    out
}

impl Crm {
    /// Change many contacts in one step that one undo takes back. Returns how many there were.
    pub fn update_contacts(&mut self, chosen: &[String], i: &Bulk) -> Result<usize> {
        self.change(By::Person, |t, step| {
            ensure!(!chosen.is_empty(), "Choose at least one contact.");
            ensure!(chosen.len() <= MANY, "At most {MANY} contacts at once.");
            let olds: Vec<Contact> = rows(t, "WHERE r.id IN (SELECT value FROM json_each(?1))", &[ids(chosen)?])?;
            ensure!(!olds.is_empty(), "Those contacts are not there any more.");
            let tag = |v: &[String]| v.iter().map(|x| line("A tag", x, 40)).collect::<Result<Vec<_>>>();
            let (add, remove) = (tag(&i.add_tags)?, tag(&i.remove_tags)?);
            let source = i.source.as_ref().map(|s| line("The source", s, 80)).transpose()?;
            let company = i.company.as_ref().map(|n| records::company_named(t, step, n)).transpose()?;
            let mut values = Values::new();
            fields::fill(t, "contact", &mut values, &Some(i.fields.clone()))?;
            let now = crate::audit::now();
            for old in &olds {
                let mut c = old.clone();
                c.tags.retain(|x| !remove.contains(x));
                c.tags.extend(add.iter().filter(|x| !x.is_empty()).cloned());
                c.tags.sort();
                c.tags.dedup();
                ensure!(c.tags.len() <= 20, "{} would have more than 20 tags.", c.name);
                if let Some(s) = &source {
                    c.source.clone_from(s);
                }
                if let Some(k) = &company {
                    c.company_id.clone_from(k);
                }
                c.do_not_contact = i.do_not_contact.unwrap_or(c.do_not_contact);
                c.fields.extend(values.clone());
                if c != *old {
                    c.updated.clone_from(&now);
                }
                step.put(Some(old), &c)?;
            }
            let n = olds.len();
            Ok((format!("Changed {n} contact{}", if n == 1 { "" } else { "s" }), n))
        })
    }

    /// People with the same phone number, or the same name and no two different companies.
    /// Nobody shares an email address: that is refused when it is typed.
    pub fn duplicates(&self) -> Result<Vec<Alike>> {
        self.snapshot(|c| {
            let read = |sql: &str| -> Result<Vec<Vec<String>>> {
                let mut q = c.prepare_cached(sql)?;
                let found = q.query_map([], |r| r.get::<_, String>(0))?.map(|r| Ok(serde_json::from_str(&r?)?)).collect();
                found
            };
            let phones = read(&format!("SELECT json_group_array(id) FROM contacts WHERE length(substr(digits(phone), -10)) >= 7 GROUP BY substr(digits(phone), -10) HAVING count(*) > 1 LIMIT {GROUPS}"))?;
            let names = read(&format!("SELECT json_group_array(id) FROM contacts GROUP BY fold(name) HAVING count(*) > 1 AND count(DISTINCT company_id) <= 1 LIMIT {GROUPS}"))?;
            let mut groups: Vec<(&'static str, Vec<String>)> = phones.into_iter().map(|g| ("phone", g)).collect();
            for g in names {
                if !groups.iter().any(|(_, had)| g.iter().all(|id| had.contains(id))) {
                    groups.push(("name", g));
                }
            }
            groups.truncate(GROUPS);
            groups.iter_mut().for_each(|g| g.1.truncate(ALIKE));
            let all: Vec<Contact> = rows(c, "WHERE r.id IN (SELECT value FROM json_each(?1)) ORDER BY r.created, r.id", &[ids(&groups.iter().flat_map(|g| g.1.clone()).collect::<Vec<_>>())?])?;
            Ok(groups.into_iter().map(|(why, g)| Alike { why, contacts: all.iter().filter(|c| g.contains(&c.id)).cloned().collect() }).collect())
        })
    }

    /// Make two contacts into one. `keep` stays, and everything about `gone` moves to it. Empty
    /// details are filled in from `gone`; `take` names the ones to take from it anyway. No address,
    /// number or tag is lost, and a "no" from either of them stays a "no".
    pub fn merge_contacts(&mut self, keep: &str, gone: &str, take: &[String]) -> Result<Contact> {
        self.change(By::Person, |t, step| {
            ensure!(keep != gone, "Choose two different contacts.");
            let (a, b): (Contact, Contact) = (get(t, keep)?, get(t, gone)?);
            outbox::idle(t, "contact_id", keep)?;
            outbox::idle(t, "contact_id", gone)?;
            let known = ["name", "role", "email", "phone", "company", "legal", "source", "consent"];
            if let Some(odd) = take.iter().find(|x| !known.contains(&x.as_str()) && !b.fields.contains_key(*x)) {
                bail!("There is nothing called {} to take.", odd.chars().take(60).collect::<String>());
            }
            let wants = |name: &str| take.iter().any(|x| x == name);
            let pick = |name: &str, mine: &String, theirs: &String| if !theirs.is_empty() && (mine.is_empty() || wants(name)) { theirs.clone() } else { mine.clone() };
            let mut c = a.clone();
            c.name = pick("name", &a.name, &b.name);
            c.role = pick("role", &a.role, &b.role);
            c.source = pick("source", &a.source, &b.source);
            c.email = pick("email", &a.email, &b.email);
            c.phone = pick("phone", &a.phone, &b.phone);
            c.more_emails = both(&c.email, &a, &b, |c| (&c.email, &c.more_emails));
            c.more_phones = both(&c.phone, &a, &b, |c| (&c.phone, &c.more_phones));
            ensure!(c.more_emails.len() <= 10 && c.more_phones.len() <= 10, "Together they have more than 11 addresses or numbers. Remove some first.");
            if b.company_id.is_some() && (a.company_id.is_none() || wants("company")) {
                c.company_id.clone_from(&b.company_id);
            }
            if b.legal != Legal::Unknown && (a.legal == Legal::Unknown || wants("legal")) {
                c.legal = b.legal;
            }
            c.consent = match (a.consent.state, b.consent.state) {
                (ConsentState::Refused, _) => &a,
                (_, ConsentState::Refused) | (ConsentState::Unknown, ConsentState::Given) => &b,
                (ConsentState::Given, ConsentState::Given) if wants("consent") => &b,
                _ => &a,
            }
            .consent
            .clone();
            c.tags.extend(b.tags.clone());
            c.tags.sort();
            c.tags.dedup();
            ensure!(c.tags.len() <= 20, "Together they have more than 20 tags. Remove some first.");
            for (id, v) in &b.fields {
                if wants(id) || !a.fields.contains_key(id) {
                    c.fields.insert(id.clone(), v.clone());
                }
            }
            c.do_not_contact = a.do_not_contact || b.do_not_contact;
            c.created = a.created.clone().min(b.created.clone());
            c.updated = crate::audit::now();
            // The one that stays comes first: undo then frees the addresses before the other needs them.
            step.put(Some(&a), &c)?;
            step.absorb(t, &b, &a)?;
            // On a deal once: not beside its owner, and not twice.
            for p in rows::<Part>(t, "WHERE (r.contact_id = ?2 AND EXISTS (SELECT 1 FROM deal_people o WHERE o.deal_id = r.deal_id AND o.contact_id = ?1)) OR (r.contact_id IN (?1, ?2) AND (SELECT d.contact_id FROM deals d WHERE d.id = r.deal_id) IN (?1, ?2))", &[keep.to_owned().into(), gone.to_owned().into()])? {
                step.drop(&p)?;
            }
            Ok((format!("Merged {} into {}", b.name, c.name), c))
        })
    }
}
