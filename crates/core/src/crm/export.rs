//! Taking the records out in formats any other program reads: CSV for lists, JSON for everything.

use super::fields::Field;
use super::kernel::{ListQuery, Page, MAX_PAGE};
use super::records::{CompanyRow, ConsentState, ContactRow};
use super::sales::DealRow;
use super::schema::TABLES;
use super::setup::{need_business, Business};
use super::store::{every, Crm};
use crate::sheet;
use anyhow::{bail, Result};
use serde_json::{Map, Value};
use std::io::{Cursor, Write};
use zip::write::SimpleFileOptions;

const README: &str = "Everything SwytchFlow holds about your business.

contacts.csv, companies.csv, deals.csv   Lists for Excel or Google Sheets. SwytchFlow can import them again.
everything.json                          Every record of every kind as it is saved, with the ids that link them.
                                         Amounts in it are in paise, cents or pence.

These files are not encrypted. Anyone who has them can read them.
The history of changes, chats, keys and sign-ins are not in here.
";

/// Every row of a list, page by page.
fn all<T>(q: &ListQuery, read: impl Fn(&ListQuery) -> Result<Page<T>>, mut row: impl FnMut(T)) -> Result<()> {
    let mut q = ListQuery { limit: MAX_PAGE, after: None, ..q.clone() };
    loop {
        let page = read(&q)?;
        page.rows.into_iter().for_each(&mut row);
        if page.next.is_none() {
            return Ok(());
        }
        q.after = page.next;
    }
}

fn money(amount: Option<i64>) -> String {
    amount.map_or(String::new(), |a| if a % 100 == 0 { (a / 100).to_string() } else { format!("{}.{:02}", a / 100, a % 100) })
}

fn heads(fixed: &[&str], own: &[&Field]) -> Vec<String> {
    fixed.iter().map(|h| (*h).to_owned()).chain(own.iter().map(|f| f.name.clone())).collect()
}

impl Crm {
    /// A list with its search, filter and order, as a CSV with every column. The headings are ones
    /// the import knows.
    pub fn export(&self, on: &str, q: &ListQuery) -> Result<String> {
        let b = need_business(self.db())?;
        let own: Vec<&Field> = b.fields.iter().filter(|f| f.on == on && !f.removed).collect();
        let mut out: Vec<Vec<String>> = vec![];
        match on {
            "contact" => {
                out.push(heads(&["Name", "Email", "Other emails", "Phone", "Other phones", "Company", "Role", "Source", "Tags", "Do not contact", "Agreed to marketing", "Added"], &own));
                all(q, |q| self.contacts(q), |r: ContactRow| {
                    let c = r.contact;
                    let agreed = match c.consent.state { ConsentState::Given => "yes", ConsentState::Refused => "no", ConsentState::Unknown => "" };
                    let mut row = vec![c.name, c.email, c.more_emails.join("; "), c.phone, c.more_phones.join("; "), r.company.unwrap_or_default(), c.role, c.source, c.tags.join("; "), if c.do_not_contact { "yes" } else { "" }.into(), agreed.into(), c.created];
                    row.extend(own.iter().map(|f| c.fields.get(&f.id).cloned().unwrap_or_default()));
                    out.push(row);
                })?;
            }
            "company" => {
                out.push(heads(&["Company", "Website", "Phone", "Address", "Country", "Tax number", "People", "Added"], &[]));
                all(q, |q| self.companies(q), |r: CompanyRow| {
                    let c = r.company;
                    out.push(vec![c.name, c.domain, c.phone, c.address, c.country, c.tax_id, r.people.to_string(), c.created]);
                })?;
            }
            "deal" => {
                out.push(heads(&["Deal", "Contact", "Company", "Stage", "Pipeline", "Amount", "Currency", "Close date", "Lost because", "Added"], &own));
                let named = |b: &Business, id: &str| b.stage(id).map(|s| (s.name.clone(), b.pipelines.iter().find(|p| p.id == s.pipeline).map_or(String::new(), |p| p.name.clone()))).unwrap_or_default();
                all(q, |q| self.deals(q), |r: DealRow| {
                    let d = r.deal;
                    let (stage, pipeline) = named(&b, &d.stage);
                    let mut row = vec![d.title, r.contact, r.company.unwrap_or_default(), stage, pipeline, money(d.amount), d.currency, d.closes, d.lost_reason, d.created];
                    row.extend(own.iter().map(|f| d.fields.get(&f.id).cloned().unwrap_or_default()));
                    out.push(row);
                })?;
            }
            _ => bail!("There is no list of that kind."),
        }
        Ok(sheet::write(out))
    }

    /// Everything as one zip file.
    pub fn export_all(&self) -> Result<Vec<u8>> {
        // One moment for all of it, also when the assistant is writing.
        self.snapshot(|c| {
            let everything = TABLES.iter().map(|t| Ok((t.name.to_owned(), Value::Array(every(c, t)?)))).collect::<Result<Map<_, _>>>()?;
            let mut z = zip::ZipWriter::new(Cursor::new(vec![]));
            for (name, text) in [
                ("READ ME.txt", README.to_owned()),
                ("contacts.csv", self.export("contact", &ListQuery::default())?),
                ("companies.csv", self.export("company", &ListQuery::default())?),
                ("deals.csv", self.export("deal", &ListQuery::default())?),
                ("everything.json", serde_json::to_string_pretty(&everything)?),
            ] {
                z.start_file(name, SimpleFileOptions::default())?;
                z.write_all(text.as_bytes())?;
            }
            Ok(z.finish()?.into_inner())
        })
    }
}
