//! What happened with a contact or a deal, in one list: calls, meetings, notes, tasks, drafts and
//! deals that moved.

use super::kernel::{line, prose, By, Page, MAX_PAGE};
use super::outbox::{cutoff, moment};
use super::records::{own_deal, Contact};
use super::store::{get, record, Crm};
use crate::files::new_id;
use anyhow::{ensure, Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActivityKind {
    Call,
    Meeting,
}

/// A call or a meeting that took place, or will. It sends nothing: an invitation is a draft.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Activity {
    pub id: String,
    pub kind: ActivityKind,
    pub title: String,
    pub text: String,
    /// UTC, as everything the app saves by itself.
    pub at: String,
    pub minutes: Option<i64>,
    pub contact_id: String,
    pub deal_id: Option<String>,
    pub created: String,
}
record!(Activity, "activity");

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivityInput {
    pub kind: ActivityKind,
    pub contact_id: String,
    pub deal_id: Option<String>,
    pub title: String,
    #[serde(default)]
    pub text: String,
    /// With its offset, `2026-12-30T15:00:00+05:30`.
    pub at: String,
    pub minutes: Option<i64>,
}

/// A moment with its offset, as it is saved.
fn utc(c: &Connection, at: &str) -> Result<String> {
    c.query_row("SELECT strftime('%Y-%m-%dT%H:%M:%SZ', ?1)", [moment(at)?], |r| r.get::<_, Option<String>>(0))?.context("That time does not exist.")
}

/// One entry of the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Moment {
    pub at: String,
    /// `call`, `meeting`, `note`, `task`, `draft` or `move`.
    pub kind: String,
    /// The record it is about. For a move, a name that is only unique in this list.
    pub id: String,
    pub title: String,
    /// More text. For a draft its state, for a task `done` or its day.
    pub detail: String,
    pub minutes: Option<i64>,
}

/// Each part reads at most one page from its own index, so a long history costs no more than a
/// short one. ?1 is the contact or deal, ?2 and ?3 the last entry of the page before, ?4 when a
/// waiting draft has expired.
fn query(col: &str, limit: usize) -> String {
    let deals = if col == "deal_id" { "= ?1" } else { "IN (SELECT id FROM deals WHERE contact_id = ?1)" };
    let part = |cols: &str, from: &str, at: &str, id: &str| format!("SELECT * FROM (SELECT {cols} FROM {from} AND ({at}, {id}) < (?2, ?3) ORDER BY {at} DESC, {id} DESC LIMIT {limit})");
    let of = |table: &str| format!("{table} r WHERE r.{col} = ?1");
    [
        part("r.at, r.kind, r.id, r.title, r.text, r.minutes", &of("activities"), "r.at", "r.id"),
        part("r.created, 'note', r.id, '', r.text, NULL", &of("notes"), "r.created", "r.id"),
        part("r.created, 'task', r.id, r.title, iif(r.done, 'done', r.due), NULL", &of("tasks"), "r.created", "r.id"),
        part(
            "r.updated, 'draft', r.id, coalesce(r.action ->> 'subject', r.action ->> 'title'), iif(r.state = 'waiting' AND r.updated < ?4, 'expired', r.state), NULL",
            &of("drafts"),
            "r.updated",
            "r.id",
        ),
        part(
            "e.at, 'move', printf('%012d-%d', c.seq, c.n) AS id, e.what, '', NULL",
            &format!("changes c JOIN events e ON e.seq = c.seq WHERE c.kind = 'deal' AND c.id {deals} AND c.before ->> 'stage' <> c.after ->> 'stage'"),
            "e.at",
            "printf('%012d-%d', c.seq, c.n)",
        ),
    ]
    .join(" UNION ALL ")
        + &format!(" ORDER BY 1 DESC, 3 DESC LIMIT {}", limit)
}

impl Crm {
    pub fn add_activity(&mut self, by: By, i: &ActivityInput) -> Result<Activity> {
        self.change(by, |t, step| {
            let who: Contact = get(t, &i.contact_id)?;
            if let Some(id) = &i.deal_id {
                own_deal(t, id, &who.id)?;
            }
            let title = line("The title", &i.title, 200)?;
            ensure!(!title.is_empty(), "Write what it was about.");
            ensure!(i.minutes.is_none_or(|m| (1..=1440).contains(&m)), "Write the length in minutes, at most one day.");
            let a = Activity { id: new_id(), kind: i.kind, title, text: prose("The text", &i.text, 8000)?, at: utc(t, &i.at)?, minutes: i.minutes, contact_id: who.id, deal_id: i.deal_id.clone(), created: crate::audit::now() };
            step.put(None, &a)?;
            Ok((format!("Logged a {} with {}", if a.kind == ActivityKind::Call { "call" } else { "meeting" }, who.name), a))
        })
    }

    /// A call or meeting is at another time than was written down.
    pub fn move_activity(&mut self, by: By, id: &str, at: &str) -> Result<Activity> {
        self.change(by, |t, step| {
            let old: Activity = get(t, id)?;
            let a = Activity { at: utc(t, at)?, ..old.clone() };
            step.put(Some(&old), &a)?;
            Ok((format!("Moved {}", a.title), a))
        })
    }

    /// The newest first. `after` is the `next` of the page before.
    pub fn contact_timeline(&self, id: &str, after: Option<&str>, limit: usize) -> Result<Page<Moment>> {
        self.timeline("contact_id", id, after, limit)
    }

    pub fn deal_timeline(&self, id: &str, after: Option<&str>, limit: usize) -> Result<Page<Moment>> {
        self.timeline("deal_id", id, after, limit)
    }

    fn timeline(&self, col: &str, id: &str, after: Option<&str>, limit: usize) -> Result<Page<Moment>> {
        let limit = limit.clamp(1, MAX_PAGE);
        // Later than any date and any id.
        let start = || ("~".to_owned(), "~".to_owned());
        let (at, last) = after.map(serde_json::from_str).transpose().context("That page is gone. Open the list again.")?.unwrap_or_else(start);
        let mut q = self.db().prepare_cached(&query(col, limit + 1))?;
        let found = q.query_map((id, at, last, cutoff()), |r| Ok(Moment { at: r.get(0)?, kind: r.get(1)?, id: r.get(2)?, title: r.get(3)?, detail: r.get(4)?, minutes: r.get(5)? }))?;
        let mut rows = found.collect::<rusqlite::Result<Vec<_>>>()?;
        let more = rows.len() > limit;
        rows.truncate(limit);
        let next = rows.last().filter(|_| more).map(|m| serde_json::to_string(&(&m.at, &m.id))).transpose()?;
        Ok(Page { rows, next })
    }
}
