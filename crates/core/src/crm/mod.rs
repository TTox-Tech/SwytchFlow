//! The CRM itself: contacts, companies, deals, tasks, notes and their history.
//!
//! * Everything lives in one SQLite file on this computer, encrypted as a whole (`file`).
//! * Every change is one transaction with one history entry that holds the record before and
//!   after (`store`). That is what makes a change by the assistant safe to undo.
//! * Nothing here talks to the internet. What leaves the computer is a draft (`outbox`), and a
//!   draft is sent only after a person approves exactly what they saw.
//!
//! Each part owns its records and rules, and may only use the parts listed for it in `layers`.

mod agenda;
mod backup;
mod export;
mod fields;
mod file;
mod filter;
mod import;
mod kernel;
#[cfg(test)]
mod layers;
mod old;
mod outbox;
mod records;
mod sales;
mod samples;
mod saved;
mod schema;
mod setup;
mod store;
#[cfg(test)]
mod tests;
mod tidy;
mod timeline;
mod views;
mod work;

pub use agenda::{Agenda, Notice, Plan, Reminders};
pub use backup::BEFORE;
pub use fields::{Field, FieldInput, FieldKind};
pub use file::FILE;
pub use import::{Counts as ImportCounts, How, Issue, Look as ImportLook};
pub use kernel::{mask_email, mask_phone, By, Filter, ListQuery, Op, Page, Rule, CURRENCIES};
pub(crate) use kernel::day;
pub use outbox::{Action, Draft, DraftRow, DraftState, Sent};
pub use records::{Company, CompanyInput, CompanyRow, Consent, ConsentState, Contact, ContactInput, ContactRow, Legal, Note};
pub use sales::{Column, Deal, DealInput, DealRow, Forecast, Month, Part, PartRow};
pub use saved::{Look, View, ViewInput};
pub use setup::{templates, Business, Outcome, Pipeline, Stage, StageInput, Template};
pub use store::{Change, Crm, Event};
pub use tidy::{Alike, Bulk};
pub use timeline::{Activity, ActivityInput, ActivityKind, Moment};
pub use views::{CompanyCard, ContactCard, DealCard, Hit, Home, Summary};
pub use work::{Finished, Task, TaskChange, TaskInput, TaskRow, KINDS, REPEATS};
