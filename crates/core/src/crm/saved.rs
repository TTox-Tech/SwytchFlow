//! Saved views: a filter, an order and the chosen columns of a list, under a name.

use super::fields;
use super::filter;
use super::kernel::{line, By, Filter};
use super::records;
use super::sales;
use super::store::{get, record, rows, Crm};
use crate::files::new_id;
use anyhow::{ensure, Context, Result};
use serde::{Deserialize, Serialize};

/// Per kind of record.
const MAX: usize = 50;

/// How a list looks.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Look {
    pub filter: Filter,
    pub sort: String,
    pub descending: bool,
    /// Names of columns, as the window calls them. Empty shows the usual ones.
    pub columns: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub id: String,
    /// The kind of record it lists.
    pub on: String,
    pub name: String,
    pub look: Look,
    /// Shown above the list.
    pub pinned: bool,
    pub created: String,
}
record!(View, "view");

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ViewInput {
    pub name: Option<String>,
    pub look: Option<Look>,
    pub pinned: Option<bool>,
}

impl View {
    fn set(&mut self, t: &rusqlite::Connection, i: ViewInput) -> Result<()> {
        if let Some(v) = &i.name {
            self.name = line("The name of the view", v, 60)?;
        }
        if let Some(v) = i.look {
            let columns = records::columns(&self.on).or((self.on == "deal").then_some(sales::COLUMNS)).with_context(|| format!("A list of {} can't have views.", self.on))?;
            let mine: Vec<_> = fields::all(t)?.into_iter().filter(|f| f.on == self.on).collect();
            filter::sql(&v.filter, columns, &mine, &mut vec![])?;
            ensure!(v.columns.len() <= 80 && v.columns.iter().chain([&v.sort]).all(|c| c.len() <= 64), "That view has too many columns.");
            self.look = v;
        }
        self.pinned = i.pinned.unwrap_or(self.pinned);
        ensure!(!self.name.is_empty(), "Enter a name for the view.");
        let others = of(t, &self.on)?;
        ensure!(!others.iter().any(|o| o.id != self.id && o.name.to_lowercase() == self.name.to_lowercase()), "There is already a view called {}.", self.name);
        ensure!(others.len() < MAX || others.iter().any(|o| o.id == self.id), "At most {MAX} views.");
        Ok(())
    }
}

fn of(c: &rusqlite::Connection, on: &str) -> Result<Vec<View>> {
    rows(c, "WHERE r.\"on\" = ?1 ORDER BY r.created, r.id", &[on.to_owned().into()])
}

impl Crm {
    pub fn views(&self, on: &str) -> Result<Vec<View>> {
        of(self.db(), on)
    }

    pub fn add_view(&mut self, on: &str, i: ViewInput) -> Result<View> {
        self.change(By::Person, |t, step| {
            let mut v = View { id: new_id(), on: on.into(), name: String::new(), look: Look::default(), pinned: true, created: crate::audit::now() };
            v.set(t, ViewInput { look: Some(i.look.unwrap_or_default()), ..i })?;
            step.put(None, &v)?;
            Ok((format!("Saved the view {}", v.name), v))
        })
    }

    pub fn update_view(&mut self, id: &str, i: ViewInput) -> Result<View> {
        self.change(By::Person, |t, step| {
            let old: View = get(t, id)?;
            let mut v = old.clone();
            v.set(t, i)?;
            step.put(Some(&old), &v)?;
            Ok((format!("Changed the view {}", v.name), v))
        })
    }

    pub fn remove_view(&mut self, id: &str) -> Result<()> {
        self.change(By::Person, |t, step| {
            let v: View = get(t, id)?;
            step.remove(t, "view", id)?;
            Ok((format!("Removed the view {}", v.name), ()))
        })
    }
}
