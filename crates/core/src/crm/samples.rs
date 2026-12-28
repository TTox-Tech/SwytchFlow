//! Made-up people to try the app with. Their ids start with `sample-`, so all of them can be taken
//! out again without touching anything a person added.
//!
//! The addresses end in example.com and the numbers are ones reserved for stories: a message sent
//! to them reaches nobody.

use super::kernel::By;
use super::outbox;
use super::records::{new_company, Company, CompanyInput, Contact, ContactInput, Note};
use super::sales::{Deal, DealInput};
use super::setup::{need_business, Outcome};
use super::store::{rows, Crm};
use super::work::Task;
use crate::files::new_id;
use anyhow::{ensure, Result};

/// Name, company, country, role, phone, where they came from, what they want, and what it is worth
/// as a share of the usual deal.
const PEOPLE: [([&str; 7], i64); 6] = [
    (["Meera Nair", "Nair Textiles", "IN", "Owner", "", "Referral", "First order"], 4),
    (["Tom Becker", "Becker & Sons", "US", "Operations manager", "+1 212 555 0142", "Website", "Yearly plan"], 10),
    (["Priya Shah", "Shah Interiors", "IN", "Partner", "", "Trade fair", "Showroom"], 7),
    (["Oliver Grant", "Grant Legal", "GB", "Office manager", "+44 20 7946 0321", "Phone call", "Trial month"], 2),
    (["Lucia Romero", "Romero Foods", "US", "Buyer", "+1 415 555 0176", "Website", "Spring season"], 6),
    (["Imran Qureshi", "", "", "", "", "Instagram", "Follow-up order"], 3),
];

fn id() -> String {
    format!("sample-{}", new_id())
}

/// The days are read from the database, which knows the clock of this computer.
fn in_days(c: &rusqlite::Connection, days: i64) -> Result<String> {
    Ok(c.query_row("SELECT date('now', 'localtime', ?1)", [format!("{days} days")], |r| r.get(0))?)
}

impl Crm {
    /// Six people with deals in every stage of this business, two tasks and a note.
    pub fn add_samples(&mut self) -> Result<()> {
        self.change(By::Person, |t, step| {
            let b = need_business(t)?;
            ensure!(rows::<Contact>(t, "WHERE r.id >= 'sample-' AND r.id < 'sample.' LIMIT 1", &[])?.is_empty(), "The sample data is here already.");
            let now = crate::audit::now();
            let stages: Vec<_> = b.stages.iter().filter(|s| s.pipeline == b.pipelines[0].id && s.outcome != Outcome::Lost).collect();
            let usual = if b.currency == "INR" { 12_500 } else { 250 };
            for (i, ([name, firm, country, role, phone, source, wants], worth)) in PEOPLE.into_iter().enumerate() {
                let mut c = Contact { id: id(), ..Contact::new() };
                let email = format!("{}@example.com", name.to_lowercase().replace(' ', "."));
                c.set(&ContactInput { name: Some(name.into()), email: Some(email), phone: Some(phone.into()), role: Some(role.into()), source: Some(source.into()), tags: Some(vec!["Sample".into()]), ..Default::default() })?;
                if !firm.is_empty() {
                    let known = rows::<Company>(t, "WHERE fold(r.name) = fold(?1) LIMIT 1", &[firm.to_owned().into()])?.pop();
                    let k = match known {
                        Some(k) => k,
                        None => {
                            let mut k = Company { id: id(), ..new_company() };
                            k.details(&CompanyInput { name: Some(firm.into()), country: Some(country.into()), ..Default::default() })?;
                            step.put(None, &k)?;
                            k
                        }
                    };
                    c.company_id = Some(k.id);
                }
                step.put(None, &c)?;
                let mut d = Deal { id: id(), ..Deal::new(&b, c.id.clone(), &now)? };
                d.set(&DealInput { title: Some(wants.into()), stage: Some(stages[i % stages.len()].id.clone()), amount: Some((worth * usual).to_string()), closes: Some(in_days(t, 7 * (i as i64 + 1))?), ..Default::default() }, &b, &now)?;
                step.put(None, &d)?;
                if i < 2 {
                    let due = in_days(t, i as i64)?;
                    step.put(None, &Task { id: id(), title: format!("{} {name}", ["Call", "Send a quote to"][i]), due: due.clone(), time: ["", "11:00"][i].into(), kind: ["call", ""][i].into(), important: i == 1, note: String::new(), repeats: String::new(), first: String::new(), done: false, contact_id: Some(c.id.clone()), deal_id: Some(d.id.clone()), created: now.clone() })?;
                    step.put(None, &Note { id: id(), text: "This is sample data. Look around, change what you like, and clear it when you are ready.".into(), contact_id: c.id, deal_id: None, created: now.clone() })?;
                }
            }
            Ok(("Added sample data".into(), ()))
        })
    }

    /// Take the sample people and companies out, with everything that was added to them.
    pub fn clear_samples(&mut self) -> Result<()> {
        self.change(By::Person, |t, step| {
            for c in rows::<Contact>(t, "WHERE r.id >= 'sample-' AND r.id < 'sample.'", &[])? {
                outbox::idle(t, "contact_id", &c.id)?;
                step.remove(t, "contact", &c.id)?;
            }
            for k in rows::<Company>(t, "WHERE r.id >= 'sample-' AND r.id < 'sample.'", &[])? {
                // Somebody the person added themselves may work there by now.
                let theirs = rows::<Contact>(t, "WHERE r.company_id = ?1 AND NOT (r.id >= 'sample-' AND r.id < 'sample.') LIMIT 1", &[k.id.clone().into()])?;
                if theirs.is_empty() {
                    step.remove(t, "company", &k.id)?;
                }
            }
            Ok(("Cleared the sample data".into(), ()))
        })
    }
}
