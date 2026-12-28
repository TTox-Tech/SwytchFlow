//! What kind of business this is. A template only sets the stages a deal goes through and a few
//! extra fields; the engine is the same for everyone.

use super::{line, CURRENCIES};
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Outcome {
    Open,
    Won,
    Lost,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stage {
    pub id: String,
    pub name: String,
    pub outcome: Outcome,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Business {
    pub name: String,
    pub template: String,
    pub currency: String,
    pub stages: Vec<Stage>,
    /// Names of the extra fields a deal can have.
    pub fields: Vec<String>,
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

fn slug(name: &str) -> String {
    name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect()
}

impl Business {
    pub fn from_template(name: &str, template: &str, currency: &str) -> Result<Business> {
        let t = TEMPLATES.iter().find(|t| t.id == template).context("Choose one of the listed business types.")?;
        let name = line("The business name", name, 120)?;
        ensure!(!name.is_empty(), "Enter the name of your business.");
        ensure!(CURRENCIES.contains(&currency), "Choose INR, USD or GBP.");
        let stage = |name: &str, outcome| Stage { id: slug(name), name: name.into(), outcome };
        let mut stages: Vec<Stage> = t.stages.iter().map(|s| stage(s, Outcome::Open)).collect();
        stages.push(stage(t.won, Outcome::Won));
        stages.push(stage(t.lost, Outcome::Lost));
        Ok(Business { name, template: t.id.into(), currency: currency.into(), stages, fields: t.fields.iter().map(|f| f.to_string()).collect() })
    }

    pub fn stage(&self, id: &str) -> Option<&Stage> {
        self.stages.iter().find(|s| s.id == id)
    }

    /// By id or by the name a person would say.
    pub fn find_stage(&self, said: &str) -> Result<&Stage> {
        let said = said.trim();
        self.stages.iter().find(|s| s.id == said || s.name.eq_ignore_ascii_case(said)).with_context(|| {
            format!("There is no stage \"{}\". The stages are: {}.", said.chars().take(60).collect::<String>(), self.stages.iter().map(|s| s.name.as_str()).collect::<Vec<_>>().join(", "))
        })
    }

    pub fn outcome(&self, stage: &str) -> Outcome {
        self.stage(stage).map_or(Outcome::Open, |s| s.outcome)
    }
}
