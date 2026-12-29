//! When things happen: the calendar, and what the person is reminded of.

use super::kernel::{clock, day};
use super::outbox::cutoff;
use super::store::Crm;
use super::work::{self, TaskRow};
use anyhow::{ensure, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

/// Something at a moment: a call or meeting that was logged, or an invitation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Plan {
    /// `call`, `meeting`, or `invite` for a draft.
    pub kind: String,
    pub id: String,
    pub title: String,
    /// UTC.
    pub at: String,
    pub minutes: Option<i64>,
    pub contact_id: String,
    pub contact: String,
    /// Of an invitation: `waiting`, `expired`, `sending`, `sent` or `unknown`.
    pub state: String,
}

/// Some days of the calendar.
#[derive(Debug, Serialize)]
pub struct Agenda {
    pub tasks: Vec<TaskRow>,
    /// Of the days around too, because these are kept in UTC. The window knows its own days.
    pub plans: Vec<Plan>,
    /// There was more than the calendar shows.
    pub cut: bool,
}

const MOST: usize = 500;
// In the queries below `+state` keeps SQLite on the index by time: sent drafts only ever grow.

/// What to be told about, and when. Kept in the settings file, so it holds nothing personal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Reminders {
    /// Show them outside the window as well.
    pub desktop: bool,
    /// Write the title in them. Off, because a locked screen may show them too.
    pub details: bool,
    /// Minutes before the time.
    pub before: u32,
    /// When to say what has a day but no time.
    pub morning: String,
    pub quiet: bool,
    pub quiet_from: String,
    pub quiet_to: String,
    pub tasks: bool,
    pub meetings: bool,
    pub approvals: bool,
}

impl Default for Reminders {
    fn default() -> Self {
        Reminders { desktop: true, details: false, before: 10, morning: "09:00".into(), quiet: false, quiet_from: "21:00".into(), quiet_to: "08:00".into(), tasks: true, meetings: true, approvals: true }
    }
}

impl Reminders {
    pub fn check(&self) -> Result<()> {
        ensure!(self.before <= 120, "Choose at most two hours before.");
        [&self.morning, &self.quiet_from, &self.quiet_to].into_iter().try_for_each(|t| clock(t).map(drop))
    }

    /// Is this a quiet time? The hours may go past midnight.
    fn hushed(&self, time: &str) -> bool {
        let (from, to) = (self.quiet_from.as_str(), self.quiet_to.as_str());
        self.quiet && if from <= to { (from..to).contains(&time) } else { time >= from || time < to }
    }

    /// The heading and the text to show on the desktop. Without `details` nothing in them comes
    /// from a record.
    pub fn words(&self, new: &[Notice]) -> (String, String) {
        let [n] = new else { return (format!("{} things need you", new.len()), "Open SwytchFlow to see them.".into()) };
        let head = match n.kind.as_str() {
            "task" => "A task is due",
            "draft" => "A draft waits for your approval",
            _ => "Something is about to start",
        };
        // What a draft says is only for the window.
        (head.into(), if self.details && n.kind != "draft" { n.title.clone() } else { "Open SwytchFlow to see it.".into() })
    }
}

/// Something the person was told about and has not dealt with.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Notice {
    /// `task`, `plan`, `invite` or `draft`.
    pub kind: String,
    pub id: String,
    /// The moment it is about: for a task its day and time on the wall clock, else UTC.
    pub at: String,
    pub told: String,
    pub seen: bool,
    pub title: String,
    pub contact: Option<String>,
}

/// The newest first. Joined to the records, so what was finished, moved, sent or removed is gone
/// from the list at once, and no title is kept twice.
fn notices(c: &Connection, limit: usize) -> Result<Vec<Notice>> {
    let mut q = c.prepare_cached(
        "SELECT n.kind, n.id, n.at, n.told, n.seen, coalesce(t.title, a.title, d.action ->> 'subject', d.action ->> 'title'),
           (SELECT name FROM contacts c WHERE c.id = coalesce(t.contact_id, a.contact_id, d.contact_id))
         FROM notices n
         LEFT JOIN tasks t ON n.kind = 'task' AND t.id = n.id AND t.done = 0 AND n.at = t.due || iif(t.time = '', '', 'T' || t.time)
         LEFT JOIN activities a ON n.kind = 'plan' AND a.id = n.id AND a.at = n.at
         LEFT JOIN drafts d ON d.id = n.id AND ((n.kind = 'draft' AND d.state = 'waiting' AND d.updated = n.at)
           OR (n.kind = 'invite' AND d.state = 'sent' AND strftime('%Y-%m-%dT%H:%M:%SZ', d.action ->> 'starts') = n.at))
         WHERE n.told > strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-31 days') AND coalesce(t.id, a.id, d.id) IS NOT NULL
         ORDER BY n.told DESC, n.kind, n.id LIMIT ?1",
    )?;
    let found = q.query_map([limit as i64], |r| Ok(Notice { kind: r.get(0)?, id: r.get(1)?, at: r.get(2)?, told: r.get(3)?, seen: r.get(4)?, title: r.get(5)?, contact: r.get(6)? }))?;
    Ok(found.collect::<rusqlite::Result<_>>()?)
}

/// What is due at ?1 (this computer's clock), or ?2 minutes later for what has a time, and was
/// not told yet. Older than 30 days is no news; a meeting that began an hour ago neither. A call
/// that was logged afterwards was never ahead, and a task written down for a moment
/// that had passed needs no reminder.
const DUE: &str = "SELECT * FROM (
   SELECT 'task' AS kind, id, due || iif(time = '', '', 'T' || time) AS at FROM tasks
     WHERE ?4 AND done = 0 AND (due = '') = 0 AND due BETWEEN date(?1, '-30 days') AND date(?1, '+1 day')
       AND iif(time = '', due || 'T' || ?3 <= ?1, due || 'T' || time <= strftime('%Y-%m-%dT%H:%M', ?1, ?2 || ' minutes'))
       AND strftime('%Y-%m-%dT%H:%M', created, 'localtime') < due || 'T' || iif(time = '', ?3, time)
   UNION ALL SELECT 'plan', id, at FROM activities
     WHERE ?5 AND at BETWEEN strftime('%Y-%m-%dT%H:%M:%SZ', ?1, 'utc', '-1 hour') AND strftime('%Y-%m-%dT%H:%M:%SZ', ?1, 'utc', ?2 || ' minutes') AND at > created
   UNION ALL SELECT 'invite', id, strftime('%Y-%m-%dT%H:%M:%SZ', action ->> 'starts') AS starts FROM drafts
     WHERE ?5 AND action ->> 'kind' = 'meeting' AND +state = 'sent'
       AND strftime('%Y-%m-%dT%H:%M:%SZ', action ->> 'starts') BETWEEN strftime('%Y-%m-%dT%H:%M:%SZ', ?1, 'utc', '-1 hour') AND strftime('%Y-%m-%dT%H:%M:%SZ', ?1, 'utc', ?2 || ' minutes')
   UNION ALL SELECT 'draft', id, updated FROM drafts WHERE ?6 AND state = 'waiting' AND \"by\" = 'agent' AND updated > ?7
 ) x WHERE NOT EXISTS (SELECT 1 FROM notices n WHERE n.kind = x.kind AND n.id = x.id AND n.at = x.at)";

impl Crm {
    /// Everything on these days, both included, as `YYYY-MM-DD`.
    pub fn agenda(&self, from: &str, to: &str) -> Result<Agenda> {
        let (from, to) = (day(from)?, day(to)?);
        self.snapshot(|c| {
            let tasks = work::between(c, &from, &to, MOST)?;
            let mut q = c.prepare_cached(
                "SELECT p.*, (SELECT name FROM contacts c WHERE c.id = p.contact_id) FROM (
                   SELECT * FROM (SELECT kind, id, title, at, minutes, contact_id, '' FROM activities WHERE at BETWEEN date(?1, '-1 day') AND date(?2, '+2 days') ORDER BY at, id LIMIT ?4)
                   UNION ALL SELECT * FROM (SELECT 'invite', id, action ->> 'title', strftime('%Y-%m-%dT%H:%M:%SZ', action ->> 'starts'), action ->> 'minutes', contact_id, iif(state = 'waiting' AND updated < ?3, 'expired', state) FROM drafts
                     WHERE action ->> 'kind' = 'meeting' AND strftime('%Y-%m-%dT%H:%M:%SZ', action ->> 'starts') BETWEEN date(?1, '-1 day') AND date(?2, '+2 days') AND +state IN ('waiting', 'sending', 'sent', 'unknown') LIMIT ?4)
                 ) p ORDER BY 4, 2",
            )?;
            let found = q.query_map((&from, &to, cutoff(), MOST as i64), |r| Ok(Plan { kind: r.get(0)?, id: r.get(1)?, title: r.get(2)?, at: r.get(3)?, minutes: r.get(4)?, contact_id: r.get(5)?, state: r.get(6)?, contact: r.get(7)? }))?;
            let plans = found.collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(Agenda { cut: tasks.len() >= MOST || plans.len() >= MOST, tasks, plans })
        })
    }

    /// Put what is due now in the list of notices, and answer with the new ones. `now` is this
    /// computer's clock. In quiet hours nothing is due; it comes when they end.
    pub fn remind(&mut self, rules: &Reminders, now: &str) -> Result<Vec<Notice>> {
        if rules.hushed(&now[11..]) {
            return Ok(vec![]);
        }
        let ask = rusqlite::params![now, rules.before, rules.morning, rules.tasks, rules.meetings, rules.approvals, cutoff()];
        // Most of the time there is nothing, and then the file is only read.
        let due: Vec<(String, String)> = self.db().prepare_cached(DUE)?.query_map(ask, |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
        if due.is_empty() {
            return Ok(vec![]);
        }
        let told = crate::audit::now();
        self.transaction(|t| {
            t.execute("DELETE FROM notices WHERE told < strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-32 days')", [])?;
            t.execute(&format!("INSERT INTO notices (told, kind, id, at) SELECT '{told}', * FROM ({DUE})"), ask)?;
            Ok(())
        })?;
        let mut new = notices(self.db(), super::kernel::MAX_PAGE)?;
        new.retain(|n| due.contains(&(n.kind.clone(), n.id.clone())) && n.told == told);
        Ok(new)
    }

    /// The newest 50 things the person was reminded of and has not dealt with.
    pub fn notices(&self) -> Result<Vec<Notice>> {
        notices(self.db(), 50)
    }

    /// The person opened the list.
    pub fn see_notices(&mut self) -> Result<()> {
        self.transaction(|t| Ok(t.execute("UPDATE notices SET seen = 1 WHERE seen = 0", []).map(drop)?))
    }
}
