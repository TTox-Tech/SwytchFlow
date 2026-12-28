//! What kind of business this is, and the pipelines its deals go through. A template only sets the
//! first stages and a few extra fields; the engine is the same for everyone.

use super::fields::{self, Field, FieldKind};
use super::kernel::{line, By, CURRENCIES};
use super::store::{find, record, rows, Crm, Step};
use anyhow::{ensure, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Open,
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pipeline {
    pub id: String,
    pub name: String,
    pub position: i64,
}
record!(Pipeline, "pipeline");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage {
    pub id: String,
    pub pipeline: String,
    pub name: String,
    pub outcome: Outcome,
    pub position: i64,
}
record!(Stage, "stage");

/// The business as it is saved: one row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Main {
    id: String,
    name: String,
    template: String,
    currency: String,
}
record!(Main, "business");
const MAIN: &str = "main";

/// The business with everything that shapes its screens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Business {
    pub name: String,
    pub template: String,
    pub currency: String,
    pub pipelines: Vec<Pipeline>,
    /// Of every pipeline, in order.
    pub stages: Vec<Stage>,
    /// Removed ones too: old values are still shown by name.
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Template {
    pub id: &'static str,
    pub name: &'static str,
    /// What this kind of business calls a deal.
    pub deal: &'static str,
    /// Open stages in order. Won and lost come after them.
    pub stages: &'static [&'static str],
    pub won: &'static str,
    pub lost: &'static str,
    pub fields: &'static [&'static str],
}

const TEMPLATES: &[Template] = &[
    Template { id: "general", name: "Any business", deal: "Deal", stages: &["New", "Talking", "Quote sent", "Deciding"], won: "Won", lost: "Lost", fields: &[] },
    Template { id: "agency", name: "Agency or freelancer", deal: "Project", stages: &["Enquiry", "Discovery call", "Proposal sent", "Negotiation"], won: "Signed", lost: "Lost", fields: &["Service", "Start date"] },
    Template { id: "real_estate", name: "Real estate", deal: "Property lead", stages: &["Enquiry", "Site visit", "Offer", "Paperwork"], won: "Closed", lost: "Dropped", fields: &["Property", "Location", "Budget"] },
    Template { id: "clinic", name: "Clinic or salon", deal: "Booking", stages: &["Enquiry", "Appointment booked", "Visited", "Follow-up"], won: "Completed", lost: "Did not come", fields: &["Service"] },
    Template { id: "shop", name: "Shop or online store", deal: "Order", stages: &["Enquiry", "Quote sent", "Order placed", "Payment due"], won: "Paid", lost: "Cancelled", fields: &["Product", "Quantity"] },
    Template { id: "coaching", name: "Coaching or school", deal: "Admission", stages: &["Enquiry", "Demo class", "Fees discussed"], won: "Joined", lost: "Not joining", fields: &["Course", "Batch"] },
    Template { id: "b2b", name: "B2B sales", deal: "Opportunity", stages: &["Qualified", "Meeting", "Proposal", "Procurement"], won: "Won", lost: "Lost", fields: &["Next step", "Competitor"] },
];

pub fn templates() -> &'static [Template] {
    TEMPLATES
}

pub(super) fn slug(name: &str) -> String {
    name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

impl Template {
    fn stages(&self) -> Vec<Stage> {
        let open = self.stages.iter().map(|s| (*s, Outcome::Open));
        let all = open.chain([(self.won, Outcome::Won), (self.lost, Outcome::Lost)]);
        all.enumerate().map(|(i, (name, outcome))| Stage { id: slug(name), pipeline: MAIN.into(), name: name.into(), outcome, position: i as i64 }).collect()
    }
}

impl Business {
    pub fn stage(&self, id: &str) -> Option<&Stage> {
        self.stages.iter().find(|s| s.id == id)
    }

    /// By id or by the name a person would say. A name that several pipelines use means the one in
    /// `pipeline`, the pipeline the deal is in.
    pub fn find_stage(&self, said: &str, pipeline: &str) -> Result<&Stage> {
        let said = said.trim();
        let named = |s: &&Stage| s.name.eq_ignore_ascii_case(said);
        self.stage(said).or_else(|| self.stages.iter().filter(named).find(|s| s.pipeline == pipeline)).or_else(|| self.stages.iter().find(named)).with_context(|| {
            format!("There is no stage \"{}\". The stages are: {}.", said.chars().take(60).collect::<String>(), self.stages.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "))
        })
    }

    pub fn outcome(&self, stage: &str) -> Outcome {
        self.stage(stage).map_or(Outcome::Open, |s| s.outcome)
    }

    /// The first pipeline's first stage: where a new deal starts.
    pub fn first_stage(&self) -> Result<&Stage> {
        self.stages.first().context("There is no stage to put a deal in.")
    }
}

/// None until the person has set it up.
pub fn business(c: &Connection) -> Result<Option<Business>> {
    let Some(m) = find::<Main>(c, MAIN)? else { return Ok(None) };
    Ok(Some(Business {
        name: m.name,
        template: m.template,
        currency: m.currency,
        pipelines: rows(c, "ORDER BY r.position, r.id", &[])?,
        stages: rows(c, "JOIN pipelines p ON p.id = r.pipeline ORDER BY p.position, p.id, r.position, r.id", &[])?,
        fields: fields::all(c)?,
    }))
}

pub fn need_business(c: &Connection) -> Result<Business> {
    business(c)?.context("Set up your business first.")
}

impl Crm {
    pub fn business(&self) -> Result<Option<Business>> {
        business(self.db())
    }

    /// Set or change the kind of business. The template sets the stages of the first pipeline and
    /// its own fields; other pipelines and fields stay. Deals in a stage that goes away move to the
    /// first new stage of the same sort (open, won or lost), so no deal disappears from the board.
    pub fn set_business(&mut self, name: &str, template: &str, currency: &str) -> Result<()> {
        let to = TEMPLATES.iter().find(|t| t.id == template).context("Choose one of the listed business types.")?;
        let name = line("The business name", name, 120)?;
        ensure!(!name.is_empty(), "Enter the name of your business.");
        ensure!(CURRENCIES.contains(&currency), "Choose INR, USD or GBP.");
        self.change(By::Person, |t, step| {
            let old = find::<Main>(t, MAIN)?;
            if old.as_ref().is_none_or(|o| o.template != to.id) {
                switch(t, step, to)?;
            }
            step.put(old.as_ref(), &Main { id: MAIN.into(), name: name.clone(), template: to.id.into(), currency: currency.into() })?;
            Ok((format!("Set up {name}"), ()))
        })
    }
}

fn switch(t: &Connection, step: &mut Step, to: &Template) -> Result<()> {
    let old: Vec<Stage> = rows(t, "WHERE r.pipeline = ?1 ORDER BY r.position", &[MAIN.to_owned().into()])?;
    if find::<Pipeline>(t, MAIN)?.is_none() {
        step.put(None, &Pipeline { id: MAIN.into(), name: "Sales".into(), position: 0 })?;
    }
    let new = to.stages();
    for s in &new {
        step.put(old.iter().find(|o| o.id == s.id), s)?;
    }
    for gone in old.iter().filter(|o| !new.iter().any(|n| n.id == o.id)) {
        let heir = new.iter().find(|n| n.outcome == gone.outcome).context("no stage")?;
        step.repoint(t, "deal", "stage", &gone.id, &heir.id)?;
        step.remove(t, "stage", &gone.id)?;
    }
    let from_templates: Vec<String> = TEMPLATES.iter().flat_map(|t| t.fields).map(|f| slug(f)).collect();
    let had = fields::all(t)?;
    for f in had.iter().filter(|f| f.on == "deal" && !f.removed && from_templates.contains(&f.id) && !to.fields.iter().any(|n| slug(n) == f.id)) {
        step.put(Some(f), &Field { removed: true, ..f.clone() })?;
    }
    for (i, name) in to.fields.iter().enumerate() {
        let id = slug(name);
        let now = had.iter().find(|f| f.id == id);
        let new = now.cloned().unwrap_or(Field { id, on: "deal".into(), name: (*name).into(), kind: FieldKind::Text, options: vec![], position: i as i64, removed: false });
        step.put(now, &Field { removed: false, ..new })?;
    }
    Ok(())
}
