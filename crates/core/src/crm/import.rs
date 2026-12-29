//! Bringing in a list from Excel or another CRM. A row is a person, and it may also name their
//! company and a deal.
//!
//! Looking at a file and importing it run the same code, so the numbers a person sees before they
//! say yes are the ones they get. What is saved already is only added to, never replaced, and the
//! whole import is one entry in the history: one undo takes it back.

use super::fields::{self, Field, FieldKind};
use super::kernel::{day, fold, line, prose, By, CURRENCIES};
use super::records::{new_company, Company, CompanyInput, Contact, ContactInput, Note};
use super::sales::{Deal, DealInput};
use super::setup::{need_business, Business, Outcome};
use super::store::{rows, Crm, Step};
use crate::files::new_id;
use crate::sheet::Sheet;
use anyhow::{ensure, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// What a column can hold, and the headings other programs and people give it. A custom field is
/// `field:` and its id, a column without a target is left out, and `new` makes a field of it.
const TARGETS: &[(&str, &[&str])] = &[
    ("name", &["name", "full name", "contact", "contact name", "customer", "customer name", "client", "client name", "lead name", "person", "display name", "associated contact", "नाम", "ग्राहक"]),
    ("first", &["first name", "given name", "first", "forename"]),
    ("last", &["last name", "surname", "family name", "last"]),
    ("email", &["email", "e-mail", "email address", "e-mail address", "mail", "email id", "work email", "home email", "other emails", "secondary email", "personal email", "e-mail value", "ईमेल"]),
    ("phone", &["phone", "phone number", "phone no", "mobile", "mobile number", "mobile no", "mobile phone", "cell", "cell phone", "telephone", "tel", "whatsapp", "whatsapp number", "contact number", "contact no", "work phone", "business phone", "home phone", "other phone", "other phones", "phone value", "फ़ोन", "फोन", "मोबाइल", "मोबाइल नंबर", "फ़ोन नंबर"]),
    ("company", &["company", "company name", "organization", "organisation", "organization name", "organisation name", "OrganizationBPName1", "account", "account name", "business", "business name", "firm", "associated company", "कंपनी"]),
    ("role", &["role", "job title", "designation", "position", "title", "organization title"]),
    ("source", &["source", "lead source", "original source", "came from", "स्रोत"]),
    ("tags", &["tags", "tag", "labels", "groups", "group membership", "segment"]),
    ("do_not_contact", &["do not contact", "dnc", "unsubscribed", "opted out", "opt out", "email opt out", "HasOptedOutOfEmail", "unsubscribed from all email"]),
    ("note", &["note", "notes", "comment", "comments", "remarks", "remark", "description", "टिप्पणी"]),
    ("domain", &["website", "domain", "company domain name", "website url", "web", "url"]),
    ("address", &["address", "street address", "billing address", "mailing address", "पता"]),
    ("country", &["country", "country code", "देश"]),
    ("tax_id", &["tax number", "tax id", "gst", "gstin", "gst number", "gst no", "vat", "vat number", "ein"]),
    ("deal", &["deal", "deal name", "deal title", "opportunity", "opportunity name", "project", "project name", "order", "order name"]),
    ("amount", &["amount", "value", "deal value", "deal amount", "price", "total", "राशि"]),
    ("currency", &["currency", "deal currency", "deal currency code"]),
    ("stage", &["stage", "deal stage", "pipeline stage", "status", "lead status"]),
    ("closes", &["close date", "closing date", "expected close", "expected close date"]),
];
/// These may take several columns. Any other takes one.
const SEVERAL: [&str; 5] = ["email", "phone", "tags", "note", "new"];
/// How many cells to look at are named one by one. All of them are counted.
const NAMED: usize = 500;

/// What the person decided about a file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct How {
    /// One target for each column.
    pub columns: Vec<String>,
    /// 03/04/2026 is the 4th of March.
    pub month_first: bool,
    /// Add what is missing to people who are here already. Without it they stay as they are.
    pub fill: bool,
    /// Put on everybody in the file.
    pub tag: String,
}

/// A cell that was left out, or a row, and why.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Issue {
    pub row: u32,
    pub column: String,
    pub value: String,
    pub why: String,
}

/// What importing a file does.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Counts {
    pub rows: usize,
    /// New people.
    pub new: usize,
    /// People who were here already and got something added.
    pub filled: usize,
    /// People who were here already and stay as they are.
    pub same: usize,
    pub companies: usize,
    pub deals: usize,
    /// Rows of which nothing is taken.
    pub skipped: usize,
    pub issues: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Look {
    pub sheets: Vec<String>,
    pub sheet: String,
    pub head: Vec<String>,
    /// The first three filled cells of each column.
    pub sample: Vec<Vec<String>>,
    /// Whether any date in it could be read in two ways.
    pub dates: bool,
    pub how: How,
    #[serde(flatten)]
    pub counts: Counts,
    /// The first few hundred.
    pub issues_named: Vec<Issue>,
    /// Why nothing can be imported yet, or empty.
    pub problem: String,
}

/// Letters only, in one form: "E-mail 1 - Value" is "emailvalue".
fn bare(head: &str) -> String {
    head.chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect()
}

/// Digits of Hindi and other Indian scripts as 0 to 9.
fn digits(text: &str) -> String {
    const ZEROS: [u32; 10] = [0x966, 0x9E6, 0xA66, 0xAE6, 0xB66, 0xBE6, 0xC66, 0xCE6, 0xD66, 0xFF10];
    text.chars().map(|c| ZEROS.iter().find_map(|z| (c as u32).checked_sub(*z).filter(|d| *d < 10)).and_then(|d| char::from_digit(d, 10)).unwrap_or(c)).collect()
}

/// The three numbers of a date like 3/4/2026, when that is what it is.
fn numbers(text: &str) -> Option<(u32, u32, u32)> {
    let p: Vec<u32> = text.split(['/', '-', '.', ' ']).filter(|p| !p.is_empty()).take(3).map(|p| p.parse().ok()).collect::<Option<_>>()?;
    (p.len() == 3 && p[0] < 100).then(|| (p[0], p[1], p[2]))
}

/// A day the way people write it, as `YYYY-MM-DD`.
fn date(text: &str, month_first: bool) -> Result<String> {
    let text = digits(text);
    let year = |y: u32| if y < 100 { y + 2000 } else { y };
    let (y, m, d) = if let Some((a, b, y)) = numbers(&text) {
        if month_first { (year(y), a, b) } else { (year(y), b, a) }
    } else {
        let parts: Vec<String> = text.split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(str::to_lowercase).collect();
        const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
        let start = |p: &String| p.chars().take_while(char::is_ascii_digit).take(4).collect::<String>().parse::<u32>().ok();
        let named = parts.iter().position(|p| p.is_ascii() && p.len() >= 3 && MONTHS.contains(&&p[..3]));
        let nums: Vec<u32> = parts.iter().filter_map(start).collect();
        match (named, nums.as_slice()) {
            // 5 Jan 2026, January 5th, 2026
            (Some(at), [d, y, ..]) if *d < 100 => (year(*y), MONTHS.iter().position(|m| parts[at].starts_with(m)).unwrap_or(0) as u32 + 1, *d),
            // 2026-01-05, also with a time after it
            (None, [y, m, _, ..]) if *y > 999 => {
                let d = parts.get(2).map(|p| p.chars().take_while(char::is_ascii_digit).collect::<String>()).and_then(|p| p.parse().ok());
                (*y, *m, d.unwrap_or(0))
            }
            _ => anyhow::bail!("This is not a date we can read. Write it like 2026-01-31."),
        }
    };
    day(&format!("{y:04}-{m:02}-{d:02}")).context("There is no such day.")
}

/// An amount as people write it, and its currency when it says so: "₹1,25,000" is ("125000", INR).
fn money(text: &str) -> Result<(String, Option<&'static str>)> {
    let mut t = digits(text).to_uppercase();
    let mut currency = None;
    for (sign, code) in [("INR", "INR"), ("₹", "INR"), ("RS.", "INR"), ("RS", "INR"), ("USD", "USD"), ("US$", "USD"), ("$", "USD"), ("GBP", "GBP"), ("£", "GBP")] {
        if t.contains(sign) {
            t = t.replace(sign, "");
            currency = Some(code);
            break;
        }
    }
    let t: String = t.trim().trim_end_matches("/-").chars().filter(|c| !c.is_whitespace()).collect();
    let (whole, part) = t.split_once('.').unwrap_or((&t, ""));
    let plain = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    // 1.250,50 and 1250,50 mean something else than 1,250.50, so a comma only counts where it groups.
    let grouped = whole.rsplit_once(',').is_none_or(|(_, last)| last.len() == 3);
    let whole: String = whole.chars().filter(|c| *c != ',').collect();
    ensure!(grouped && !whole.is_empty() && plain(&whole) && plain(part), "This is not an amount we can read. Write it like 50000 or 1250.50.");
    Ok((if part.len() > 2 { format!("{:.2}", format!("{whole}.{part}").parse::<f64>()?) } else if part.is_empty() { whole } else { format!("{whole}.{part}") }, currency))
}

fn yes(text: &str) -> Result<bool> {
    match fold(text).as_str() {
        "yes" | "y" | "true" | "1" | "x" | "unsubscribed" | "opted out" | "हाँ" | "हां" => Ok(true),
        "no" | "n" | "false" | "0" | "subscribed" | "नहीं" => Ok(false),
        _ => anyhow::bail!("Write yes or no."),
    }
}

/// The part of a phone number that is the same with and without the country.
fn tail(phone: &str) -> String {
    let d: Vec<char> = phone.chars().filter(char::is_ascii_digit).collect();
    d[d.len().saturating_sub(10)..].iter().collect()
}

/// Several addresses or numbers in one cell.
fn split(text: &str) -> impl Iterator<Item = &str> {
    text.split([',', ';', '/', '\n', '|']).flat_map(|p| p.split(":::")).map(str::trim).filter(|p| !p.is_empty())
}

/// What each column is, as far as its heading says.
fn guess(s: &Sheet, all: &[Field], b: &Business) -> How {
    let mut used: HashSet<String> = HashSet::new();
    let columns: Vec<String> = s.head.iter().map(|h| {
        let h = bare(h);
        let own = all.iter().filter(|f| !f.removed && !h.is_empty() && bare(&f.name) == h).map(|f| format!("field:{}", f.id));
        let known = TARGETS.iter().filter(|(_, names)| names.iter().any(|n| bare(n) == h)).map(|(t, _)| (*t).to_owned());
        let to = own.chain(known).find(|t| SEVERAL.contains(&t.as_str()) || !used.contains(t)).unwrap_or_default();
        used.insert(to.clone());
        to
    }).collect();
    let seen: Vec<(u32, u32, u32)> = columns.iter().enumerate().filter(|(_, t)| is_date(t, all)).flat_map(|(i, _)| s.rows.iter().filter_map(move |(_, r)| numbers(&digits(&r[i])))).collect();
    let month_first = seen.iter().any(|d| d.1 > 12) || (b.currency == "USD" && !seen.iter().any(|d| d.0 > 12));
    How { columns, month_first, fill: true, tag: String::new() }
}

fn field<'a>(target: &str, all: &'a [Field]) -> Option<&'a Field> {
    let id = target.strip_prefix("field:")?;
    all.iter().find(|f| f.id == id && !f.removed)
}

fn is_date(target: &str, all: &[Field]) -> bool {
    target == "closes" || field(target, all).is_some_and(|f| f.kind == FieldKind::Date)
}

/// Records by id, each as it was and as it is now, in the order they came.
struct Set<T> {
    list: Vec<(Option<T>, T)>,
    at: HashMap<String, usize>,
}

impl<T: Clone> Set<T> {
    fn new() -> Self {
        Set { list: vec![], at: HashMap::new() }
    }

    /// Known by these keys from now on. A key that is taken stays with the first.
    fn keys(&mut self, at: usize, keys: impl IntoIterator<Item = String>) {
        for k in keys {
            self.at.entry(k).or_insert(at);
        }
    }

    fn add(&mut self, was: Option<T>, now: T, keys: impl IntoIterator<Item = String>) -> usize {
        self.list.push((was, now));
        self.keys(self.list.len() - 1, keys);
        self.list.len() - 1
    }
}

fn json<T: Serialize>(list: &[T]) -> Result<rusqlite::types::Value> {
    Ok(serde_json::to_string(list)?.into())
}

/// Two spellings of one name: "Asha" and "Asha Rao", but not "Asha Rao" and "Ben".
fn alike(a: &str, b: &str) -> bool {
    let (a, b) = (fold(a), fold(b));
    a.split(' ').any(|w| b.split(' ').any(|x| x == w))
}

/// Set it whole or not at all.
fn set(c: &mut Contact, i: &ContactInput) -> Result<()> {
    let mut next = c.clone();
    next.set(i)?;
    *c = next;
    Ok(())
}

/// Work out everything the import does. Nothing is saved: that is what the step is for.
fn build(t: &Connection, step: &mut Step, s: &Sheet, how: &How) -> Result<(Counts, Vec<Issue>)> {
    let b = need_business(t)?;
    let now = crate::audit::now();
    ensure!(how.columns.len() == s.head.len(), "The columns changed. Choose the file again.");
    for (i, c) in how.columns.iter().enumerate() {
        ensure!(c.is_empty() || c == "new" || TARGETS.iter().any(|(t, _)| t == c) || field(c, &b.fields).is_some(), "Column {} goes to something that is not there.", i + 1);
        ensure!(c.is_empty() || SEVERAL.contains(&c.as_str()) || !how.columns[..i].contains(c), "Two columns go to the same place. Leave one of them out.");
    }
    ensure!(how.columns.iter().any(|c| ["name", "first", "last", "email", "phone", "company"].contains(&c.as_str())), "Say which column has the name, the email, the phone number or the company.");
    let tag = line("A tag", &how.tag, 40)?;

    // Columns that become a field. One with the same name is used again.
    let (mut fields, mut to) = (b.fields.clone(), how.columns.clone());
    for (i, c) in to.iter_mut().enumerate().filter(|(_, c)| *c == "new") {
        let name = line("The field name", &s.head[i], 60)?;
        ensure!(!name.is_empty(), "Column {} has no heading, so it can't become a field.", i + 1);
        let mine = |f: &&Field| f.on == "contact" && !f.removed;
        let same = fields.iter().filter(mine).find(|f| fold(&f.name) == fold(&name)).map(|f| f.id.clone());
        let id = match same {
            Some(id) => id,
            None => {
                let mine: Vec<&Field> = fields.iter().filter(mine).collect();
                ensure!(mine.len() < fields::MAX, "At most {} fields.", fields::MAX);
                let f = Field { id: new_id(), on: "contact".into(), name, kind: FieldKind::Text, options: vec![], position: mine.iter().map(|f| f.position).max().unwrap_or(-1) + 1, removed: false };
                step.put(None, &f)?;
                fields.push(f);
                fields[fields.len() - 1].id.clone()
            }
        };
        *c = format!("field:{id}");
    }

    // Everybody and every company the file may mean, read at once.
    let cells = |what: &'static str| { let to = &to; s.rows.iter().flat_map(move |(_, r)| to.iter().zip(r).filter(move |(t, v)| *t == what && !v.is_empty()).map(|(_, v)| v.as_str())) };
    let mails: Vec<String> = cells("email").flat_map(split).map(str::to_lowercase).collect();
    let phones: Vec<String> = cells("phone").flat_map(split).map(|p| tail(&digits(p))).filter(|p| p.len() >= 7).collect();
    let one = |r: &[String], what: &str| to.iter().position(|t| t == what).map_or("", |i| r[i].as_str()).to_owned();
    let name_of = |r: &[String]| { let n = one(r, "name"); if n.is_empty() { format!("{} {}", one(r, "first"), one(r, "last")).trim().to_owned() } else { n } };
    let names: Vec<String> = s.rows.iter().map(|(_, r)| fold(&name_of(r))).filter(|n| !n.is_empty()).collect();
    let firms: Vec<String> = cells("company").map(fold).collect();
    let (mut people, mut companies) = (Set::<Contact>::new(), Set::<Company>::new());
    // A name and a number may belong to several people. An address is one person's.
    let (mut named, mut called) = (HashMap::<String, Vec<usize>>::new(), HashMap::<String, Vec<usize>>::new());
    for c in rows::<Contact>(t, "WHERE r.id IN (SELECT contact FROM addresses WHERE email IN (SELECT value FROM json_each(?1)) UNION SELECT id FROM contacts WHERE substr(digits(phone), -10) IN (SELECT value FROM json_each(?2)) UNION SELECT id FROM contacts WHERE fold(name) IN (SELECT value FROM json_each(?3))) ORDER BY r.created, r.id", &[json(&mails)?, json(&phones)?, json(&names)?])? {
        let at = people.add(Some(c.clone()), c.clone(), [&[c.email][..], &c.more_emails].concat());
        named.entry(fold(&c.name)).or_default().push(at);
        [&[c.phone][..], &c.more_phones].concat().iter().for_each(|p| called.entry(tail(p)).or_default().push(at));
    }
    let here = people.list.len();
    for c in rows::<Company>(t, "WHERE fold(r.name) IN (SELECT value FROM json_each(?1))", &[json(&firms)?])? {
        let key = fold(&c.name);
        companies.add(Some(c.clone()), c, [key]);
    }
    let ids: Vec<&str> = people.list.iter().map(|(_, c)| c.id.as_str()).collect();
    let mut sold: HashSet<(String, String)> = rows::<Deal>(t, "WHERE r.contact_id IN (SELECT value FROM json_each(?1))", &[json(&ids)?])?.into_iter().map(|d| (d.contact_id, fold(&d.title))).collect();
    let mut wrote: HashSet<(String, String)> = rows::<Note>(t, "WHERE r.contact_id IN (SELECT value FROM json_each(?1))", &[json(&ids)?])?.into_iter().map(|n| (n.contact_id, n.text)).collect();

    let (mut n, mut issues) = (Counts { rows: s.rows.len(), ..Default::default() }, vec![]);
    let (mut touched, mut met) = (HashSet::new(), HashSet::new());
    for (row, r) in &s.rows {
        let mut bad = |i: Option<usize>, why: String| {
            n.issues += 1;
            if issues.len() < NAMED {
                issues.push(Issue { row: *row, column: i.map(|i| s.head[i].clone()).unwrap_or_default(), value: i.map(|i| r[i].chars().take(120).collect()).unwrap_or_default(), why });
            }
        };
        let filled: Vec<(usize, &str, &str)> = to.iter().enumerate().filter(|(i, t)| !t.is_empty() && !r[*i].is_empty()).map(|(i, t)| (i, t.as_str(), r[i].as_str())).collect();
        let has = |what: &[&str]| filled.iter().any(|(_, t, _)| what.contains(t));
        let on_deal = |t: &str| ["deal", "amount", "stage", "closes"].contains(&t) || field(t, &fields).is_some_and(|f| f.on == "deal");

        // The company first: a person may belong to it.
        let firm = one(r, "company");
        let mut works_at = None;
        if !firm.is_empty() {
            let at = match companies.at.get(&fold(&firm)) {
                Some(at) => Some(*at),
                None => {
                    let mut c = new_company();
                    match c.details(&CompanyInput { name: Some(firm.clone()), ..Default::default() }) {
                        Ok(()) => { n.companies += 1; Some(companies.add(None, c, [fold(&firm)])) }
                        Err(e) => { bad(to.iter().position(|t| t == "company"), e.to_string()); None }
                    }
                }
            };
            works_at = at;
        }
        let deal = filled.iter().any(|(_, t, _)| on_deal(t));
        let person = has(&["name", "first", "last", "email"]) || deal || (has(&["phone"]) && firm.is_empty());
        if let Some(at) = works_at.filter(|_| how.fill || companies.list.get(works_at.unwrap_or(0)).is_some_and(|c| c.0.is_none())) {
            let c = &mut companies.list[at].1;
            for (i, t, v) in &filled {
                let v = Some((*v).to_owned());
                let (empty, input) = match *t {
                    "domain" => (c.domain.is_empty(), CompanyInput { domain: v, ..Default::default() }),
                    "address" => (c.address.is_empty(), CompanyInput { address: v, ..Default::default() }),
                    "country" => (c.country.is_empty(), CompanyInput { country: v.map(|v| country(&v)), ..Default::default() }),
                    "tax_id" => (c.tax_id.is_empty(), CompanyInput { tax_id: v, ..Default::default() }),
                    "phone" if !person => (c.phone.is_empty(), CompanyInput { phone: v.map(|v| digits(&v)), ..Default::default() }),
                    _ => continue,
                };
                if let Err(e) = if empty { c.details(&input) } else { Ok(()) } {
                    bad(Some(*i), e.to_string());
                }
            }
        } else if firm.is_empty() {
            for (i, t, _) in &filled {
                if ["domain", "address", "country", "tax_id"].contains(t) {
                    bad(Some(*i), "This belongs to a company, and the row names none.".into());
                }
            }
        }
        if !person {
            if works_at.is_none() {
                n.skipped += 1;
                bad(None, "There is no name, email, phone number or company in this row.".into());
            }
            continue;
        }

        // Who it is: the same address, else the same number and name, else only the name.
        let said = name_of(r);
        let (mut mail, mut phone) = (vec![], vec![]);
        for (i, t, v) in &filled {
            for part in if *t == "email" || *t == "phone" { split(v).collect() } else { vec![] } {
                let (list, checked) = if *t == "email" { (&mut mail, super::records::email(part)) } else { (&mut phone, super::records::phone(&digits(part))) };
                match checked {
                    Ok(v) => list.push((*i, v)),
                    Err(e) => bad(Some(*i), e.to_string()),
                }
            }
        }
        let same = |at: usize| said.is_empty() || alike(&people.list[at].1.name, &said);
        let by_mail = mail.iter().find_map(|(_, m)| people.at.get(m).copied()).filter(|at| same(*at));
        let by_phone = || phone.iter().filter_map(|(_, p)| called.get(&tail(p))).flatten().copied().find(|at| same(*at));
        let by_name = || named.get(&fold(&said)).filter(|l| mail.is_empty() && phone.is_empty() && l.len() == 1).map(|l| l[0]);
        let at = match by_mail.or_else(by_phone).or_else(by_name) {
            Some(at) => at,
            None => {
                let mut c = Contact { created: now.clone(), updated: now.clone(), ..Contact::new() };
                let name = [said.as_str(), mail.first().map_or("", |m| &m.1), firm.as_str(), phone.first().map_or("", |p| &p.1)].into_iter().find(|x| !x.is_empty()).unwrap_or("").to_owned();
                if let Err(e) = c.set(&ContactInput { name: Some(name), ..Default::default() }) {
                    n.skipped += 1;
                    bad(to.iter().position(|t| t == "name" || t == "first"), e.to_string());
                    continue;
                }
                let key = fold(&c.name);
                let at = people.add(None, c, []);
                named.entry(key).or_default().push(at);
                at
            }
        };
        met.insert(at);
        if at < here && !how.fill {
            continue;
        }
        // Only what is empty is filled in. A cell that does not fit is named and left out.
        for (i, m) in mail {
            if let Some(other) = people.at.get(&m).filter(|o| **o != at) {
                bad(Some(i), format!("{} already has that email address.", people.list[*other].1.name));
                continue;
            }
            let c = &mut people.list[at].1;
            if c.email.is_empty() { c.email = m.clone() } else if c.email != m && !c.more_emails.contains(&m) && c.more_emails.len() < 10 { c.more_emails.push(m.clone()) }
            people.keys(at, [m]);
        }
        for (_, p) in phone {
            let c = &mut people.list[at].1;
            let had = std::iter::once(&c.phone).chain(&c.more_phones).any(|x| tail(x) == tail(&p));
            if c.phone.is_empty() { c.phone = p.clone() } else if !had && c.more_phones.len() < 10 { c.more_phones.push(p.clone()) }
            called.entry(tail(&p)).or_default().push(at);
        }
        let c = &mut people.list[at].1;
        if c.company_id.is_none() {
            c.company_id = works_at.map(|k| companies.list[k].1.id.clone());
        }
        for (i, t, v) in &filled {
            let v = *v;
            let done = match *t {
                "role" if c.role.is_empty() => set(c, &ContactInput { role: Some(v.into()), ..Default::default() }),
                "source" if c.source.is_empty() => set(c, &ContactInput { source: Some(v.into()), ..Default::default() }),
                "tags" => { let tags = split(v).map(|t| t.trim_start_matches("* ").to_owned()).chain(c.tags.clone()).collect(); set(c, &ContactInput { tags: Some(tags), ..Default::default() }) }
                // A no is taken over. Nothing in a file takes a no back.
                "do_not_contact" => yes(v).map(|no| c.do_not_contact |= no),
                "note" => prose("The note", v, 8000).and_then(|text| if wrote.insert((c.id.clone(), text.clone())) {
                    touched.insert(at);
                    step.put(None, &Note { id: new_id(), text, contact_id: c.id.clone(), deal_id: None, created: now.clone() })
                } else { Ok(()) }),
                t => match field(t, &fields).filter(|f| f.on == "contact" && !c.fields.contains_key(&f.id)) {
                    Some(f) => typed(f, v, how).map(|v| { c.fields.insert(f.id.clone(), v); }),
                    None => Ok(()),
                },
            };
            if let Err(e) = done {
                bad(Some(*i), e.to_string());
            }
        }
        if !tag.is_empty() && !c.tags.contains(&tag) {
            let tags = c.tags.iter().cloned().chain([tag.clone()]).collect();
            set(c, &ContactInput { tags: Some(tags), ..Default::default() }).unwrap_or_else(|e| bad(None, e.to_string()));
        }
        if !deal {
            continue;
        }
        let title = Some(one(r, "deal")).filter(|t| !t.is_empty()).unwrap_or_else(|| c.name.clone());
        if !sold.insert((c.id.clone(), fold(&title))) {
            continue;
        }
        let mut d = Deal::new(&b, c.id.clone(), &now)?;
        if let Err(e) = d.set(&DealInput { title: Some(title), ..Default::default() }, &b, &now) {
            bad(to.iter().position(|t| t == "deal"), e.to_string());
            continue;
        }
        for (i, t, v) in &filled {
            let done = match *t {
                "amount" => money(v).and_then(|(amount, currency)| d.set(&DealInput { amount: Some(amount), currency: currency.map(str::to_owned), ..Default::default() }, &b, &now)),
                "currency" => money(&format!("1{v}")).ok().and_then(|m| m.1).map(|c| d.currency = c.to_owned()).with_context(|| format!("Only {} for now.", CURRENCIES.join(", "))),
                "stage" => stage(&b, v).and_then(|s| d.set(&DealInput { stage: Some(s), ..Default::default() }, &b, &now)),
                "closes" => date(v, how.month_first).map(|v| d.closes = v),
                t => match field(t, &fields).filter(|f| f.on == "deal") {
                    Some(f) => typed(f, v, how).map(|v| { d.fields.insert(f.id.clone(), v); }),
                    None => Ok(()),
                },
            };
            if let Err(e) = done {
                bad(Some(*i), e.to_string());
            }
        }
        step.put(None, &d)?;
        touched.insert(at);
        n.deals += 1;
    }
    for (was, c) in &companies.list {
        step.put(was.as_ref(), c)?;
    }
    for (at, (was, c)) in people.list.iter_mut().enumerate() {
        match was {
            None => n.new += 1,
            Some(w) if w != c => { n.filled += 1; c.updated.clone_from(&now); }
            Some(_) if touched.contains(&at) => n.filled += 1,
            Some(_) if met.contains(&at) => n.same += 1,
            Some(_) => {}
        }
        step.put(was.as_ref(), c)?;
    }
    Ok((n, issues))
}

/// A value for a custom field, in the form it is kept in.
fn typed(f: &Field, v: &str, how: &How) -> Result<String> {
    match f.kind {
        FieldKind::Date => date(v, how.month_first),
        FieldKind::Number => f.check(&digits(v), None),
        FieldKind::YesNo => yes(v).map(|y| if y { "yes" } else { "no" }.into()),
        _ => f.check(v, None),
    }
}

/// The names other programs write for the three countries most people here sell to.
fn country(v: &str) -> String {
    match bare(v).as_str() {
        "india" | "भारत" => "IN",
        "unitedkingdom" | "uk" | "greatbritain" | "england" | "scotland" | "wales" => "GB",
        "unitedstates" | "usa" | "unitedstatesofamerica" | "america" => "US",
        _ => v,
    }
    .into()
}

/// A stage by its name, or by saying won or lost as other programs do.
fn stage(b: &Business, v: &str) -> Result<String> {
    let at = |o: Outcome| b.stages.iter().find(|s| s.outcome == o).map(|s| s.id.clone());
    let word = bare(v);
    let ended = if word.ends_with("won") { at(Outcome::Won) } else if word.ends_with("lost") { at(Outcome::Lost) } else { None };
    b.find_stage(v, "").map(|s| s.id.clone()).or_else(|e| ended.ok_or(e))
}

impl Crm {
    /// What importing this file would do. Without `how`, the columns are guessed.
    pub fn look_at_import(&self, s: &Sheet, how: Option<How>) -> Result<Look> {
        self.snapshot(|c| {
            let b = need_business(c)?;
            let how = how.unwrap_or_else(|| guess(s, &b.fields, &b));
            // A file we can't make sense of yet still shows its columns, to be chosen by hand.
            let (counts, issues, problem) = match build(c, &mut Step::default(), s, &how) {
                Ok((n, issues)) => (n, issues, String::new()),
                Err(e) => (Counts { rows: s.rows.len(), ..Default::default() }, vec![], e.to_string()),
            };
            let dates = how.columns.iter().enumerate().filter(|(_, t)| is_date(t, &b.fields)).any(|(i, _)| s.rows.iter().any(|(_, r)| numbers(&digits(&r[i])).is_some_and(|d| d.0 <= 12 && d.1 <= 12)));
            let sample = (0..s.head.len()).map(|i| s.rows.iter().map(|(_, r)| &r[i]).filter(|v| !v.is_empty()).take(3).map(|v| v.chars().take(80).collect()).collect()).collect();
            Ok(Look { sheets: s.names.clone(), sheet: s.name.clone(), head: s.head.clone(), sample, dates, how, counts, issues_named: issues, problem })
        })
    }

    /// Import a file. All of it or, when something fails, nothing.
    pub fn import(&mut self, s: &Sheet, how: &How, file: &str) -> Result<Counts> {
        let file = line("The file name", file, 200).unwrap_or_default();
        self.change(By::Person, |t, step| {
            let n = build(t, step, s, how)?.0;
            Ok((format!("Imported {} row{} from {}", n.rows - n.skipped, if n.rows - n.skipped == 1 { "" } else { "s" }, if file.is_empty() { "a file" } else { &file }), n))
        })
    }
}
