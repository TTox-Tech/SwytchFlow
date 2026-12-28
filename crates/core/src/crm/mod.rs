//! The CRM itself: contacts, companies, deals, tasks, notes and their history.
//!
//! * Everything lives in one SQLite file on this computer, encrypted as a whole (`file`).
//! * Every change is one transaction with one history entry that holds the record before and
//!   after (`store`). That is what makes a change by the assistant safe to undo.
//! * Nothing here talks to the internet. What leaves the computer is a draft (`outbox`), and a
//!   draft is sent only after a person approves exactly what they saw.
//!
//! Each part owns its records and rules, and may only use the parts listed for it in `layers`.

mod backup;
mod fields;
mod file;
mod kernel;
#[cfg(test)]
mod layers;
mod old;
mod outbox;
mod records;
mod sales;
mod schema;
mod setup;
mod store;
#[cfg(test)]
mod tests;
mod timeline;
mod views;
mod work;

pub use backup::BEFORE;
pub use fields::{Field, FieldInput, FieldKind};
pub use file::FILE;
pub use kernel::{mask_email, mask_phone, By, ListQuery, Page, CURRENCIES};
pub(crate) use kernel::day;
pub use outbox::{Action, Draft, DraftRow, DraftState, Sent};
pub use records::{Company, CompanyInput, Consent, ConsentState, Contact, ContactInput, ContactRow, Legal, Note};
pub use sales::{Column, Deal, DealInput, DealRow};
pub use setup::{templates, Business, Outcome, Pipeline, Stage, StageInput, Template};
pub use store::{Change, Crm, Event};
pub use timeline::{Activity, ActivityInput, ActivityKind, Moment};
pub use views::{ContactCard, Hit, Home, Summary};
pub use work::{Task, TaskInput, TaskRow};
