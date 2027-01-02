//! Everything that would leave this computer waits here as a draft.
//!
//! * The assistant can write a draft. Only a person can approve one, in the window.
//! * An approval counts for exactly what was on the screen: it carries the draft's hash, and any
//!   later change makes a new hash.
//! * A draft is marked "sending" on disk before the call is made. If the app dies then, the draft
//!   comes back as "unknown". It is never sent again by itself: a person checks first.
//! * A draft waits 24 hours. After that a person has to renew it before it can be approved.

use super::kernel::{day, line, prose, By};
use super::records::{own_deal, ConsentState, Contact};
use super::store::{get, record, rows, rows_with, save, Crm};
use crate::files::new_id;
use anyhow::{bail, ensure, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const MAX_WAITING: usize = 200;
const LIFE: u64 = 24 * 3600;

/// A waiting draft last touched before this has expired. Nothing runs at that moment: the state is
/// saved as waiting and read as expired.
pub(super) fn cutoff() -> String {
    crate::audit::rfc3339(crate::audit::parse_rfc3339(&crate::audit::now()).unwrap_or(u64::MAX).saturating_sub(LIFE))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Email {
        to: String,
        subject: String,
        body: String,
        /// Advertising, and not an answer or an agreed follow-up. Needs their consent.
        #[serde(default)]
        marketing: bool,
    },
    /// `starts` is local time with its offset, `2026-12-30T15:00:00+05:30`.
    Meeting { with: String, title: String, starts: String, minutes: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftState {
    Waiting,
    /// It waited too long. A person can renew it.
    Expired,
    Sending,
    Sent,
    /// It certainly did not go out.
    Failed,
    /// Nobody knows if it went out. A person has to look.
    Unknown,
    Rejected,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Draft {
    pub id: String,
    pub contact_id: String,
    pub deal_id: Option<String>,
    pub action: Action,
    pub by: By,
    pub state: DraftState,
    /// What the person approves. Kept with the draft so the window never works it out itself.
    pub hash: String,
    /// Why it failed, or what the other side called it.
    pub note: String,
    pub created: String,
    pub updated: String,
}

record!(Draft, "draft");

impl Draft {
    fn aged(mut self) -> Draft {
        if self.state == DraftState::Waiting && self.updated < cutoff() {
            self.state = DraftState::Expired;
        }
        self
    }
}

/// A draft with the names of the person it is for and the deal it is about.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DraftRow {
    #[serde(flatten)]
    pub draft: Draft,
    pub contact: String,
    pub deal: Option<String>,
}

const EXTRA: &str = ", (SELECT name FROM contacts c WHERE c.id = r.contact_id) AS contact, (SELECT title FROM deals d WHERE d.id = r.deal_id) AS deal";

/// How an attempt to send ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    /// The provider said yes; this is its own id for it.
    Yes(String),
    /// It certainly did not go out, for this reason.
    No(String),
    /// A timeout or a broken answer: it may have gone out.
    Unsure(String),
}

fn hash(id: &str, contact_id: &str, action: &Action) -> Result<String> {
    let mut h = Sha256::new();
    // Two reviews of identical text must not accept each other's clicks.
    h.update(b"swytchflow draft v2\0");
    h.update(new_id().as_bytes());
    h.update(serde_json::to_vec(&(id, contact_id, action))?);
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// `2026-12-30T15:00:00+05:30`: a day that exists, a time, and an offset, so nobody has to guess
/// the time zone.
pub(super) fn moment(text: &str) -> Result<String> {
    let t = text.trim();
    let two = |from: usize| t.get(from..from + 2).filter(|p| p.bytes().all(|b| b.is_ascii_digit())).and_then(|p| p.parse::<u32>().ok());
    let at = |i: usize| t.as_bytes().get(i).copied();
    let good = t.is_ascii() && t.len() == 25 && day(&t[..10]).is_ok() && at(10) == Some(b'T') && at(13) == Some(b':') && at(16) == Some(b':') && at(22) == Some(b':')
        && matches!(at(19), Some(b'+' | b'-'))
        && two(11).is_some_and(|h| h < 24) && two(14).is_some_and(|m| m < 60) && two(17).is_some_and(|s| s < 60)
        && two(20).is_some_and(|h| h <= 14) && two(23).is_some_and(|m| m < 60);
    ensure!(good, "Write the start like 2026-12-30T15:00:00+05:30, with the time zone.");
    Ok(t.to_owned())
}

/// Our own check, before anything reaches Swytchcode: a call it would refuse is better not made,
/// because a refused call can be reported to the workspace with what was in it.
fn check(who: &Contact, action: &Action) -> Result<Action> {
    ensure!(!who.do_not_contact, "{} asked not to be contacted.", who.name);
    ensure!(!who.email.is_empty(), "{} has no email address yet.", who.name);
    let keys = |text: &str| crate::redact::redact(text).1;
    Ok(match action {
        Action::Email { to, subject, body, marketing } => {
            ensure!(*to == who.email, "The address is not the one saved for {}.", who.name);
            let (subject, body) = (line("The subject", subject, 200)?, prose("The email", body, 20_000)?);
            ensure!(!subject.is_empty() && !body.is_empty(), "An email needs a subject and a text.");
            ensure!(!keys(&subject) && !keys(&body), "The email contains something that looks like a password or key.");
            ensure!(!marketing || who.consent.state == ConsentState::Given, "{} has not agreed to marketing. Record their consent first.", who.name);
            Action::Email { to: to.clone(), subject, body, marketing: *marketing }
        }
        Action::Meeting { with, title, starts, minutes } => {
            ensure!(*with == who.email, "The address is not the one saved for {}.", who.name);
            let title = line("The title", title, 200)?;
            ensure!(!title.is_empty(), "A meeting needs a title.");
            ensure!(!keys(&title), "The title contains something that looks like a password or key.");
            ensure!((5..=480).contains(minutes), "A meeting takes 5 minutes to 8 hours.");
            Action::Meeting { with: with.clone(), title, starts: moment(starts)?, minutes: *minutes }
        }
    })
}

/// Refuse to remove what a message on its way belongs to. `col` is `contact_id` or `deal_id`.
pub(super) fn idle(t: &Connection, col: &str, id: &str) -> Result<()> {
    let on_its_way = rows::<Draft>(t, &format!("WHERE r.{col} = ?1 AND +r.state = 'sending' LIMIT 1"), &[id.to_owned().into()])?;
    ensure!(on_its_way.is_empty(), "Something is being sent for this. Wait until that is finished.");
    Ok(())
}

/// The newest drafts of one contact.
pub(super) fn of_contact(c: &Connection, id: &str, limit: usize) -> Result<Vec<Draft>> {
    Ok(rows::<Draft>(c, &format!("WHERE r.contact_id = ?1 ORDER BY r.updated DESC LIMIT {limit}"), &[id.to_owned().into()])?.into_iter().map(Draft::aged).collect())
}

/// The newest drafts about one deal.
pub(super) fn of_deal(c: &Connection, id: &str, limit: usize) -> Result<Vec<Draft>> {
    Ok(rows::<Draft>(c, &format!("WHERE r.deal_id = ?1 ORDER BY r.updated DESC LIMIT {limit}"), &[id.to_owned().into()])?.into_iter().map(Draft::aged).collect())
}

/// Drafts that wait for a person: to approve them, or to look whether they went out.
pub(super) fn needs_person(c: &Connection) -> Result<Vec<DraftRow>> {
    rows_with::<Draft, _>(c, EXTRA, "WHERE r.state IN ('waiting', 'unknown') AND (r.state = 'unknown' OR r.updated >= ?1) ORDER BY r.created DESC, r.id DESC", &[cutoff().into()])
}

/// The newest drafts nobody has to look at any more.
pub(super) fn settled(c: &Connection, limit: usize) -> Result<Vec<DraftRow>> {
    let of = format!("WHERE r.state <> 'unknown' AND (r.state <> 'waiting' OR r.updated < ?1) ORDER BY r.created DESC, r.id DESC LIMIT {limit}");
    let found: Vec<DraftRow> = rows_with::<Draft, _>(c, EXTRA, &of, &[cutoff().into()])?;
    Ok(found.into_iter().map(|r| DraftRow { draft: r.draft.aged(), ..r }).collect())
}

fn keep(t: &Connection, d: &mut Draft) -> Result<()> {
    if d.state == DraftState::Waiting {
        d.hash = hash(&d.id, &d.contact_id, &d.action)?;
    }
    d.updated = crate::audit::now();
    save(t, &*d)
}

impl Crm {
    /// The newest drafts, whatever became of them.
    pub fn drafts(&self, limit: usize) -> Result<Vec<Draft>> {
        Ok(rows::<Draft>(self.db(), &format!("ORDER BY r.created DESC, r.id DESC LIMIT {limit}"), &[])?.into_iter().map(Draft::aged).collect())
    }

    /// The newest drafts that no longer wait for anybody.
    pub fn past_drafts(&self, limit: usize) -> Result<Vec<DraftRow>> {
        settled(self.db(), limit)
    }

    pub fn draft(&self, id: &str) -> Result<Draft> {
        Ok(get::<Draft>(self.db(), id)?.aged())
    }

    fn add_draft(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, make: impl FnOnce(&Contact) -> Action) -> Result<Draft> {
        self.transaction(|t| {
            let who: Contact = get(t, contact_id)?;
            if let Some(id) = deal_id {
                own_deal(t, id, &who.id)?;
            }
            ensure!(needs_person(t)?.len() < MAX_WAITING, "Too many drafts are waiting. Decide on those first.");
            let action = check(&who, &make(&who))?;
            let (id, now) = (new_id(), crate::audit::now());
            let mut d = Draft { hash: String::new(), id, contact_id: who.id, deal_id: deal_id.map(str::to_owned), action, by, state: DraftState::Waiting, note: String::new(), created: now.clone(), updated: now };
            keep(t, &mut d)?;
            Ok(d)
        })
    }

    /// The address always comes from the contact, never from the caller: the assistant can't pick
    /// where a mail goes.
    pub fn draft_email(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, subject: &str, body: &str, marketing: bool) -> Result<Draft> {
        self.add_draft(by, contact_id, deal_id, |who| Action::Email { to: who.email.clone(), subject: subject.into(), body: body.into(), marketing })
    }

    pub fn draft_meeting(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, title: &str, starts: &str, minutes: u32) -> Result<Draft> {
        self.add_draft(by, contact_id, deal_id, |who| Action::Meeting { with: who.email.clone(), title: title.into(), starts: starts.into(), minutes })
    }

    /// The person changed the text. The hash changes with it, so an older approval no longer fits.
    /// The address is the contact's current one.
    pub fn edit_draft(&mut self, id: &str, seen: &str, action: &Action) -> Result<Draft> {
        self.transaction(|t| {
            let mut d = waiting(t, id, seen)?;
            let who: Contact = get(t, &d.contact_id)?;
            let mut action = action.clone();
            match &mut action {
                Action::Email { to, .. } => to.clone_from(&who.email),
                Action::Meeting { with, .. } => with.clone_from(&who.email),
            }
            d.action = check(&who, &action)?;
            keep(t, &mut d)?;
            Ok(d)
        })
    }

    /// The person still wants an expired draft. It is checked again and waits another 24 hours.
    pub fn renew_draft(&mut self, id: &str) -> Result<Draft> {
        self.transaction(|t| {
            let mut d: Draft = get(t, id)?;
            ensure!(d.clone().aged().state == DraftState::Expired, "This draft has not expired.");
            let who: Contact = get(t, &d.contact_id)?;
            ensure!(check(&who, &d.action)? == d.action, "The contact changed since this was written. Write it again.");
            keep(t, &mut d)?;
            Ok(d)
        })
    }

    /// The person said no, or the assistant took its own draft back.
    pub fn reject_draft(&mut self, by: By, id: &str) -> Result<Draft> {
        self.transaction(|t| {
            let mut d: Draft = get(t, id)?;
            ensure!(d.state == DraftState::Waiting, "This draft is no longer waiting.");
            ensure!(by == By::Person || d.by == By::Agent, "That draft was written by a person.");
            d.state = DraftState::Rejected;
            keep(t, &mut d)?;
            Ok(d)
        })
    }

    /// The person approved what they saw (`seen` is its hash). Marks the draft as sending, makes
    /// the call and records how it ended. A second approval of the same draft finds it no longer
    /// waiting, so it can't go out twice.
    pub fn approve_and_send(&mut self, id: &str, seen: &str, send: impl FnOnce(&Draft) -> Sent) -> Result<Draft> {
        // Hold the OS lease across the call, but never a database transaction.
        let _lease = crate::lease::Lease::take_for(&self.dir, "sending a draft")?;
        let draft = self.transaction(|t| {
            let mut d = waiting(t, id, seen)?;
            // The contact may have changed since: a new address, or "do not contact me".
            let who: Contact = get(t, &d.contact_id)?;
            ensure!(check(&who, &d.action)? == d.action, "The contact changed since this was written. Write it again.");
            d.state = DraftState::Sending;
            keep(t, &mut d)?;
            Ok(d)
        })?;
        let result = send(&draft);
        self.transaction(|t| {
            let mut d: Draft = get(t, id)?;
            ensure!(d.state == DraftState::Sending, "This draft changed while it was being sent.");
            (d.state, d.note) = match result {
                Sent::Yes(theirs) => (DraftState::Sent, theirs),
                Sent::No(why) => (DraftState::Failed, why),
                Sent::Unsure(why) => (DraftState::Unknown, why),
            };
            d.note = d.note.chars().filter(|c| !c.is_control()).take(300).collect();
            keep(t, &mut d)?;
            Ok(d)
        })
    }

    /// Run once when the app starts, before anything can be sent: whatever was on its way when the
    /// app stopped is now unknown.
    pub fn recover_drafts(&mut self) -> Result<usize> {
        let _lease = crate::lease::Lease::take_for(&self.dir, "checking interrupted sends")?;
        self.transaction(|t| {
            let mut n = 0;
            for mut d in rows::<Draft>(t, "WHERE r.state = 'sending'", &[])? {
                d.state = DraftState::Unknown;
                d.note = "The app stopped while this was being sent.".into();
                keep(t, &mut d)?;
                n += 1;
            }
            Ok(n)
        })
    }

    /// The person looked in their mailbox or calendar. "Not there" makes it wait for a new
    /// approval; it is not sent by this.
    pub fn settle_draft(&mut self, id: &str, went_out: bool) -> Result<Draft> {
        self.transaction(|t| {
            let mut d: Draft = get(t, id)?;
            match d.state {
                DraftState::Unknown | DraftState::Failed if !went_out => d.state = DraftState::Waiting,
                DraftState::Unknown => d.state = DraftState::Sent,
                _ => bail!("There is nothing to settle for this draft."),
            }
            d.note = String::new();
            keep(t, &mut d)?;
            Ok(d)
        })
    }
}

fn waiting(t: &Connection, id: &str, seen: &str) -> Result<Draft> {
    let d = get::<Draft>(t, id)?.aged();
    ensure!(d.state != DraftState::Expired, "This draft waited for more than 24 hours. Renew it and read it again.");
    ensure!(d.state == DraftState::Waiting, "This draft is no longer waiting.");
    ensure!(d.hash == seen, "This draft changed after you opened it. Read it again.");
    Ok(d)
}
