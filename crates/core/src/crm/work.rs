//! Tasks: what somebody has to do, and when. A day and a time are the ones on the wall where the
//! person is, so 9 o'clock stays 9 o'clock when the clocks change.

use super::kernel::{clock, day, line, prose, By};
use super::records::Contact;
use super::sales::Deal;
use super::store::{get, record, rows, rows_with, Crm};
use crate::files::new_id;
use anyhow::{ensure, Context, Result};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// What sort of work a task is. Empty is anything else.
pub const KINDS: [&str; 4] = ["", "call", "email", "meeting"];

/// How a task comes back, in days and in months. Empty is once.
pub const REPEATS: [&str; 8] = ["", "day", "weekday", "week", "two_weeks", "month", "quarter", "year"];
fn every(repeats: &str) -> (i64, i64) {
    match repeats {
        "week" => (7, 0),
        "two_weeks" => (14, 0),
        "month" => (0, 1),
        "quarter" => (0, 3),
        "year" => (0, 12),
        _ => (1, 0),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    /// `YYYY-MM-DD`, or empty.
    pub due: String,
    /// `HH:MM`, or empty for any time that day.
    pub time: String,
    /// One of `KINDS`.
    pub kind: String,
    pub important: bool,
    pub note: String,
    /// One of `REPEATS`.
    pub repeats: String,
    /// The day a repeating task began. The next days are counted from here, so putting one off
    /// does not move the others.
    pub first: String,
    pub done: bool,
    pub contact_id: Option<String>,
    pub deal_id: Option<String>,
    pub created: String,
}
record!(Task, "task");

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TaskInput {
    pub title: String,
    pub due: String,
    pub time: String,
    pub kind: String,
    pub important: bool,
    pub note: String,
    pub repeats: String,
    pub contact_id: Option<String>,
    pub deal_id: Option<String>,
}

/// Only what is given changes. A new day alone puts off this one; `repeats` starts the count
/// again from the task's day.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TaskChange {
    pub title: Option<String>,
    pub due: Option<String>,
    pub time: Option<String>,
    pub kind: Option<String>,
    pub important: Option<bool>,
    pub note: Option<String>,
    pub repeats: Option<String>,
}

/// A task with the names of what it is about.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskRow {
    #[serde(flatten)]
    pub task: Task,
    pub contact: Option<String>,
    pub deal: Option<String>,
}

/// A task that was ticked, and the one that took its place if it repeats.
#[derive(Debug, Clone, Serialize)]
pub struct Finished {
    #[serde(flatten)]
    pub task: Task,
    pub next: Option<Task>,
}

const EXTRA: &str = ", (SELECT name FROM contacts c WHERE c.id = r.contact_id) AS contact, (SELECT title FROM deals d WHERE d.id = r.deal_id) AS deal";

/// Open tasks, the earliest day on top and what matters first in each day; tasks without a day
/// come after dated ones.
pub(super) fn open(c: &Connection, limit: usize) -> Result<Vec<TaskRow>> {
    rows_with::<Task, _>(c, EXTRA, &format!("WHERE r.done = 0 ORDER BY r.due = '', r.due, r.important DESC, r.time = '', r.time, r.created, r.id LIMIT {limit}"), &[])
}

/// Tasks of these days, done ones too.
pub(super) fn between(c: &Connection, from: &str, to: &str, limit: usize) -> Result<Vec<TaskRow>> {
    rows_with::<Task, _>(c, EXTRA, &format!("WHERE r.done IN (0, 1) AND (r.due = '') = 0 AND r.due BETWEEN ?1 AND ?2 ORDER BY r.due, r.time, r.id LIMIT {limit}"), &[from.to_owned().into(), to.to_owned().into()])
}

/// One contact's tasks, open ones first.
pub(super) fn of_contact(c: &Connection, id: &str, limit: usize) -> Result<Vec<Task>> {
    rows(c, &format!("WHERE r.contact_id = ?1 ORDER BY r.done, r.due = '', r.due LIMIT {limit}"), &[id.to_owned().into()])
}

/// One deal's tasks, open ones first.
pub(super) fn of_deal(c: &Connection, id: &str, limit: usize) -> Result<Vec<Task>> {
    rows(c, &format!("WHERE r.deal_id = ?1 ORDER BY r.done, r.due = '', r.due LIMIT {limit}"), &[id.to_owned().into()])
}

/// The first day of the series after `day`. The 31st becomes the last day of a shorter month.
pub(super) fn next_day(c: &Connection, repeats: &str, first: &str, day: &str) -> Result<String> {
    let (days, months) = every(repeats);
    // 40,000 days are more than a century, so the search always ends.
    c.prepare_cached(
        "WITH RECURSIVE n (k) AS (SELECT 1 UNION ALL SELECT k + 1 FROM n WHERE k < 40000)
         SELECT d FROM (SELECT date(?1, (k * ?2) || ' days', (k * ?3) || ' months', 'floor') AS d FROM n) WHERE d > ?4 AND (?5 = 0 OR strftime('%w', d) BETWEEN '1' AND '5') LIMIT 1",
    )?
    .query_row((first, days, months, day, repeats == "weekday"), |r| r.get(0))
    .optional()?
    .context("There is no next day for this task.")
}

/// Checked and put in one form. A time or a repeat needs a day to count from.
fn check(mut t: Task) -> Result<Task> {
    t.title = line("The task", &t.title, 200)?;
    ensure!(!t.title.is_empty(), "Enter what to do.");
    t.note = prose("The note", &t.note, 8000)?;
    for (text, rule) in [(&mut t.due, day as fn(&str) -> Result<String>), (&mut t.time, clock)] {
        *text = if text.trim().is_empty() { String::new() } else { rule(text)? };
    }
    ensure!(KINDS.contains(&t.kind.as_str()), "A task is a call, an email, a meeting or nothing special.");
    ensure!(REPEATS.contains(&t.repeats.as_str()), "A task repeats every {}.", REPEATS[1..].join(", "));
    ensure!(!t.due.is_empty() || (t.time.is_empty() && t.repeats.is_empty()), "Choose a day too.");
    if t.repeats.is_empty() {
        t.first.clear();
    }
    Ok(t)
}

impl Crm {
    pub fn open_tasks(&self, limit: usize) -> Result<Vec<TaskRow>> {
        open(self.db(), limit)
    }

    pub fn add_task(&mut self, by: By, i: &TaskInput) -> Result<Task> {
        self.change(by, |t, step| {
            let i = i.clone();
            let mut task = Task { id: new_id(), title: i.title, first: i.due.trim().to_owned(), due: i.due, time: i.time, kind: i.kind, important: i.important, note: i.note, repeats: i.repeats, done: false, contact_id: i.contact_id, deal_id: i.deal_id, created: crate::audit::now() };
            task = check(task)?;
            if let Some(id) = &task.deal_id {
                let deal: Deal = get(t, id)?;
                ensure!(task.contact_id.as_ref().is_none_or(|c| *c == deal.contact_id), "That deal belongs to another contact.");
                task.contact_id = Some(deal.contact_id);
            } else if let Some(id) = &task.contact_id {
                get::<Contact>(t, id)?;
            }
            step.put(None, &task)?;
            Ok((format!("Added the task {}", task.title), task))
        })
    }

    /// Change a task or put it off.
    pub fn change_task(&mut self, by: By, id: &str, i: &TaskChange) -> Result<Task> {
        self.change(by, |t, step| {
            let old: Task = get(t, id)?;
            let mut task = old.clone();
            for (to, from) in [(&mut task.title, &i.title), (&mut task.due, &i.due), (&mut task.time, &i.time), (&mut task.kind, &i.kind), (&mut task.note, &i.note), (&mut task.repeats, &i.repeats)] {
                if let Some(v) = from {
                    to.clone_from(v);
                }
            }
            task.important = i.important.unwrap_or(task.important);
            if i.repeats.is_some() {
                task.first = task.due.trim().to_owned();
            }
            let task = check(task)?;
            step.put(Some(&old), &task)?;
            let moved = (&task.due, &task.time) != (&old.due, &old.time) && !task.due.is_empty();
            Ok((if moved { format!("Moved {} to {} {}", task.title, task.due, task.time).trim_end().to_owned() } else { format!("Changed the task {}", task.title) }, task))
        })
    }

    /// Tick a task, or open it again. One that repeats leaves its next one behind, so opening the
    /// ticked one again does not make two series. Late ones are not made up for: the next day is
    /// always after today.
    pub fn finish_task(&mut self, by: By, id: &str, done: bool) -> Result<Finished> {
        let now = self.clock()?;
        self.finish_task_on(by, id, done, &now[..10])
    }

    pub(super) fn finish_task_on(&mut self, by: By, id: &str, done: bool, today: &str) -> Result<Finished> {
        self.change(by, |t, step| {
            let old: Task = get(t, id)?;
            let mut next = None;
            let mut task = Task { done, ..old.clone() };
            if done && !old.done && !old.repeats.is_empty() {
                let due = next_day(t, &old.repeats, &old.first, today.max(&old.due))?;
                next = Some(Task { id: new_id(), due, created: crate::audit::now(), ..old.clone() });
                task.repeats.clear();
                task.first.clear();
            }
            step.put(Some(&old), &task)?;
            if let Some(n) = &next {
                step.put(None, n)?;
            }
            let back = next.as_ref().map_or(String::new(), |n| format!(". It comes back on {}", n.due));
            Ok((format!("{} {}{back}", if done { "Finished" } else { "Reopened" }, task.title), Finished { task, next }))
        })
    }

    /// The time on this computer's clock, `2026-12-30T15:00`.
    pub fn clock(&self) -> Result<String> {
        Ok(self.db().query_row("SELECT strftime('%Y-%m-%dT%H:%M', 'now', 'localtime')", [], |r| r.get(0))?)
    }
}
