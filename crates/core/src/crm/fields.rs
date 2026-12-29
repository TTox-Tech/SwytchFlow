//! Custom fields: what a business wants to keep that SwytchFlow has no column for.
//!
//! A value is kept under its field's id, so renaming a field touches no record. A removed field
//! only disappears from the screens: its values stay, and putting it back brings them back.

use super::kernel::{day, line, By};
use super::store::{get, record, rows, Crm};
use crate::files::new_id;
use anyhow::{ensure, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Values by field id, in one written form per kind of field.
pub type Values = BTreeMap<String, String>;

/// The kinds of record that can have custom fields.
const ON: [&str; 2] = ["contact", "deal"];
/// Per kind of record, not counting removed ones.
pub(super) const MAX: usize = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FieldKind {
    Text,
    Number,
    /// `YYYY-MM-DD`.
    Date,
    /// One of `options`.
    Choice,
    /// `yes` or `no`.
    YesNo,
    /// An `https://` address.
    Link,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Field {
    pub id: String,
    /// The kind of record that has it.
    pub on: String,
    pub name: String,
    pub kind: FieldKind,
    pub options: Vec<String>,
    pub position: i64,
    pub removed: bool,
}
record!(Field, "field");

/// What can be set on a field. The kind of record and the kind of value never change: saved
/// values would no longer fit.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldInput {
    pub name: Option<String>,
    pub options: Option<Vec<String>>,
    pub position: Option<i64>,
    pub removed: Option<bool>,
}

impl Field {
    fn set(&mut self, i: &FieldInput) -> Result<()> {
        if let Some(v) = &i.name {
            self.name = line("The field name", v, 60)?;
        }
        if let Some(v) = &i.options {
            let mut seen = vec![];
            for o in v.iter().map(|o| line("An option", o, 80)).collect::<Result<Vec<_>>>()? {
                if !o.is_empty() && !seen.contains(&o) {
                    seen.push(o);
                }
            }
            self.options = seen;
        }
        self.position = i.position.unwrap_or(self.position);
        self.removed = i.removed.unwrap_or(self.removed);
        ensure!(!self.name.is_empty(), "Enter a name for the field.");
        ensure!(self.kind != FieldKind::Choice || (1..=100).contains(&self.options.len()), "Give 1 to 100 options to choose from.");
        ensure!(self.kind == FieldKind::Choice || self.options.is_empty(), "Only a choice has options.");
        Ok(())
    }

    /// The value in its written form. `had` is what is saved now: an option that was taken off the
    /// list since may stay where it is.
    pub(super) fn check(&self, text: &str, had: Option<&String>) -> Result<String> {
        let v = line(&self.name, text, 1000)?;
        if v.is_empty() || had == Some(&v) {
            return Ok(v);
        }
        Ok(match self.kind {
            FieldKind::Text => v,
            FieldKind::Date => day(&v)?,
            FieldKind::Number => number(&v).with_context(|| format!("{} must be a number.", self.name))?,
            FieldKind::YesNo => match v.to_lowercase().as_str() {
                "yes" | "true" => "yes".into(),
                "no" | "false" => "no".into(),
                _ => anyhow::bail!("{} must be yes or no.", self.name),
            },
            FieldKind::Choice => self.options.iter().find(|o| o.eq_ignore_ascii_case(&v)).cloned().with_context(|| format!("{} must be one of: {}.", self.name, self.options.join(", ")))?,
            FieldKind::Link => {
                let good = url::Url::parse(&v).is_ok_and(|u| u.scheme() == "https" && u.host().is_some() && u.username().is_empty() && u.password().is_none());
                ensure!(good, "{} must be a web address that starts with https://.", self.name);
                v
            }
        })
    }
}

/// "1,250.50" as "1250.5". At most 15 digits, so sorting it as a number stays exact.
fn number(text: &str) -> Option<String> {
    let t: String = text.chars().filter(|c| *c != ',' && !c.is_whitespace()).collect();
    let (minus, t) = t.strip_prefix('-').map_or(("", t.as_str()), |r| ("-", r));
    let (whole, part) = t.split_once('.').unwrap_or((t, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !digits(whole) || !digits(part) || whole.len() + part.len() > 15 {
        return None;
    }
    let (whole, part) = (whole.trim_start_matches('0'), part.trim_end_matches('0'));
    let whole = if whole.is_empty() { "0" } else { whole };
    let minus = if whole == "0" && part.is_empty() { "" } else { minus };
    Some(if part.is_empty() { format!("{minus}{whole}") } else { format!("{minus}{whole}.{part}") })
}

/// In the order people see them.
pub fn all(c: &Connection) -> Result<Vec<Field>> {
    rows(c, "ORDER BY r.\"on\", r.position, r.id", &[])
}

/// Put what was typed into a record's values. A field is named by its id or its name.
pub fn fill(c: &Connection, on: &str, values: &mut Values, typed: &Option<Values>) -> Result<()> {
    let Some(typed) = typed.as_ref().filter(|t| !t.is_empty()) else { return Ok(()) };
    let fields = all(c)?;
    for (said, text) in typed {
        let f = fields
            .iter()
            .find(|f| f.on == on && !f.removed && (f.id == *said || f.name.eq_ignore_ascii_case(said.trim())))
            .with_context(|| format!("There is no field \"{}\" on a {on}.", said.chars().take(60).collect::<String>()))?;
        let v = f.check(text, values.get(&f.id))?;
        if v.is_empty() {
            values.remove(&f.id);
        } else {
            values.insert(f.id.clone(), v);
        }
    }
    Ok(())
}

fn unique(c: &Connection, f: &Field) -> Result<()> {
    let others: Vec<Field> = all(c)?.into_iter().filter(|o| o.on == f.on && !o.removed && o.id != f.id).collect();
    ensure!(f.removed || others.len() < MAX, "At most {MAX} fields.");
    ensure!(f.removed || !others.iter().any(|o| o.name.to_lowercase() == f.name.to_lowercase()), "There is already a field called {}.", f.name);
    Ok(())
}

impl Crm {
    pub fn add_field(&mut self, on: &str, kind: FieldKind, i: &FieldInput) -> Result<Field> {
        self.change(By::Person, |t, step| {
            ensure!(ON.contains(&on), "A {on} can't have fields of its own.");
            let last = all(t)?.iter().filter(|f| f.on == on).map(|f| f.position).max().unwrap_or(-1);
            let mut f = Field { id: new_id(), on: on.into(), name: String::new(), kind, options: vec![], position: last + 1, removed: false };
            f.set(i)?;
            unique(t, &f)?;
            step.put(None, &f)?;
            Ok((format!("Added the field {}", f.name), f))
        })
    }

    /// Rename, move, remove or put back a field. No record is touched.
    pub fn update_field(&mut self, id: &str, i: &FieldInput) -> Result<Field> {
        self.change(By::Person, |t, step| {
            let old: Field = get(t, id)?;
            let mut f = old.clone();
            f.set(i)?;
            unique(t, &f)?;
            step.put(Some(&old), &f)?;
            let did = if f.removed && !old.removed { "Removed" } else { "Changed" };
            Ok((format!("{did} the field {}", f.name), f))
        })
    }
}
