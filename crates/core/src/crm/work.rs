//! Tasks: what somebody has to do, and by when.

use super::kernel::{day, line, By};
use super::records::Contact;
use super::sales::Deal;
use super::store::{get, record, rows, rows_with, Crm};
use crate::files::new_id;
use anyhow::{ensure, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    /// `YYYY-MM-DD`, or empty.
    pub due: String,
    pub done: bool,
    pub contact_id: Option<String>,
    pub deal_id: Option<String>,
    pub created: String,
}
record!(Task, "task");

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TaskInput {
    pub title: String,
    #[serde(default)]
    pub due: String,
    pub contact_id: Option<String>,
    pub deal_id: Option<String>,
}

/// A task with the names of what it is about.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRow {
    #[serde(flatten)]
    pub task: Task,
    pub contact: Option<String>,
    pub deal: Option<String>,
}

const EXTRA: &str = ", (SELECT name FROM contacts c WHERE c.id = r.contact_id) AS contact, (SELECT title FROM deals d WHERE d.id = r.deal_id) AS deal";

/// Open tasks, the earliest due on top; tasks without a day come after dated ones.
pub(super) fn open(c: &Connection, limit: usize) -> Result<Vec<TaskRow>> {
    rows_with::<Task, _>(c, EXTRA, &format!("WHERE r.done = 0 ORDER BY r.due = '', r.due, r.created, r.id LIMIT {limit}"), &[])
}

/// One contact's tasks, open ones first.
pub(super) fn of_contact(c: &Connection, id: &str, limit: usize) -> Result<Vec<Task>> {
    rows(c, &format!("WHERE r.contact_id = ?1 ORDER BY r.done, r.due = '', r.due LIMIT {limit}"), &[id.to_owned().into()])
}

/// One deal's tasks, open ones first.
pub(super) fn of_deal(c: &Connection, id: &str, limit: usize) -> Result<Vec<Task>> {
    rows(c, &format!("WHERE r.deal_id = ?1 ORDER BY r.done, r.due = '', r.due LIMIT {limit}"), &[id.to_owned().into()])
}

impl Crm {
    pub fn open_tasks(&self, limit: usize) -> Result<Vec<TaskRow>> {
        open(self.db(), limit)
    }

    pub fn add_task(&mut self, by: By, i: &TaskInput) -> Result<Task> {
        self.change(by, |t, step| {
            let title = line("The task", &i.title, 200)?;
            ensure!(!title.is_empty(), "Enter what to do.");
            let due = if i.due.trim().is_empty() { String::new() } else { day(&i.due)? };
            let mut task = Task { id: new_id(), title, due, done: false, contact_id: i.contact_id.clone(), deal_id: i.deal_id.clone(), created: crate::audit::now() };
            if let Some(id) = &i.deal_id {
                let deal: Deal = get(t, id)?;
                ensure!(task.contact_id.as_ref().is_none_or(|c| *c == deal.contact_id), "That deal belongs to another contact.");
                task.contact_id = Some(deal.contact_id);
            } else if let Some(id) = &i.contact_id {
                get::<Contact>(t, id)?;
            }
            step.put(None, &task)?;
            Ok((format!("Added the task {}", task.title), task))
        })
    }

    pub fn finish_task(&mut self, by: By, id: &str, done: bool) -> Result<Task> {
        self.change(by, |t, step| {
            let old: Task = get(t, id)?;
            let task = Task { done, ..old.clone() };
            step.put(Some(&old), &task)?;
            Ok((format!("{} {}", if done { "Finished" } else { "Reopened" }, task.title), task))
        })
    }
}
