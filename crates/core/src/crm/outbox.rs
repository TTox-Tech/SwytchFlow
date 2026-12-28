//! Everything that would leave this computer waits here as a draft.
//!
//! * The assistant can write a draft. Only a person can approve one, in the window.
//! * An approval counts for exactly what was on the screen: it carries the draft's hash, and any
//!   later change makes a new hash.
//! * A draft is marked "sending" on disk before the call is made. If the app dies then, the draft
//!   comes back as "unknown". It is never sent again by itself: a person checks first.

use super::records::Record;
use super::store::{all, get, write};
use super::*;
use crate::files::new_id;
use anyhow::{bail, ensure, Result};
use rusqlite::Transaction;
use sha2::{Digest, Sha256};

const MAX_WAITING: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Action {
    Email { to: String, subject: String, body: String },
    /// `starts` is local time with its offset, `2026-12-30T15:00:00+05:30`.
    Meeting { with: String, title: String, starts: String, minutes: u32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftState {
    Waiting,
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

impl Record for Draft {
    const KIND: &'static str = "draft";
    fn id(&self) -> &str {
        &self.id
    }
}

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
    h.update(b"swytchflow draft v1\0");
    h.update(serde_json::to_vec(&(id, contact_id, action))?);
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// `2026-12-30T15:00:00+05:30`: a day that exists, a time, and an offset, so nobody has to guess
/// the time zone.
fn moment(text: &str) -> Result<String> {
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
        Action::Email { to, subject, body } => {
            ensure!(*to == who.email, "The address is not the one saved for {}.", who.name);
            let (subject, body) = (line("The subject", subject, 200)?, prose("The email", body, 20_000)?);
            ensure!(!subject.is_empty() && !body.is_empty(), "An email needs a subject and a text.");
            ensure!(!keys(&subject) && !keys(&body), "The email contains something that looks like a password or key.");
            Action::Email { to: to.clone(), subject, body }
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

/// True while something is on its way to this contact.
pub(super) fn busy(t: &Transaction, contact_id: &str) -> Result<bool> {
    Ok(all::<Draft>(t)?.iter().any(|d| d.contact_id == contact_id && d.state == DraftState::Sending))
}

fn save(t: &Transaction, d: &mut Draft) -> Result<()> {
    d.updated = crate::audit::now();
    write(t, Draft::KIND, &d.id, Some(&serde_json::to_value(&*d)?))
}

impl Crm {
    /// Drafts, newest first.
    pub fn drafts(&self) -> Result<Vec<Draft>> {
        let mut v: Vec<Draft> = self.all()?;
        v.sort_by(|a, b| b.created.cmp(&a.created).then_with(|| b.id.cmp(&a.id)));
        Ok(v)
    }

    fn add_draft(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, make: impl FnOnce(&Contact) -> Action) -> Result<Draft> {
        self.transaction(|t| {
            let who: Contact = get(t, contact_id)?;
            if let Some(id) = deal_id {
                ensure!(get::<Deal>(t, id)?.contact_id == who.id, "That deal belongs to another contact.");
            }
            ensure!(all::<Draft>(t)?.iter().filter(|d| d.state == DraftState::Waiting).count() < MAX_WAITING, "Too many drafts are waiting. Decide on those first.");
            let action = check(&who, &make(&who))?;
            let (id, now) = (new_id(), crate::audit::now());
            let mut d = Draft { hash: hash(&id, &who.id, &action)?, id, contact_id: who.id, deal_id: deal_id.map(str::to_owned), action, by, state: DraftState::Waiting, note: String::new(), created: now.clone(), updated: now };
            save(t, &mut d)?;
            Ok(d)
        })
    }

    /// The address always comes from the contact, never from the caller: the assistant can't pick
    /// where a mail goes.
    pub fn draft_email(&mut self, by: By, contact_id: &str, deal_id: Option<&str>, subject: &str, body: &str) -> Result<Draft> {
        self.add_draft(by, contact_id, deal_id, |who| Action::Email { to: who.email.clone(), subject: subject.into(), body: body.into() })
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
            d.hash = hash(&d.id, &d.contact_id, &d.action)?;
            save(t, &mut d)?;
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
            save(t, &mut d)?;
            Ok(d)
        })
    }

    /// The person approved what they saw (`seen` is its hash). Marks the draft as sending, makes
    /// the call and records how it ended. A second approval of the same draft finds it no longer
    /// waiting, so it can't go out twice.
    pub fn approve_and_send(&mut self, id: &str, seen: &str, send: impl FnOnce(&Draft) -> Sent) -> Result<Draft> {
        let draft = self.transaction(|t| {
            let mut d = waiting(t, id, seen)?;
            // The contact may have changed since: a new address, or "do not contact me".
            let who: Contact = get(t, &d.contact_id)?;
            ensure!(check(&who, &d.action)? == d.action, "The contact changed since this was written. Write it again.");
            d.state = DraftState::Sending;
            save(t, &mut d)?;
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
            save(t, &mut d)?;
            Ok(d)
        })
    }

    /// Run once when the app starts, before anything can be sent: whatever was on its way when the
    /// app stopped is now unknown.
    pub fn recover_drafts(&mut self) -> Result<usize> {
        self.transaction(|t| {
            let mut n = 0;
            for mut d in all::<Draft>(t)?.into_iter().filter(|d| d.state == DraftState::Sending) {
                d.state = DraftState::Unknown;
                d.note = "The app stopped while this was being sent.".into();
                save(t, &mut d)?;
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
            save(t, &mut d)?;
            Ok(d)
        })
    }
}

fn waiting(t: &Transaction, id: &str, seen: &str) -> Result<Draft> {
    let d: Draft = get(t, id)?;
    ensure!(d.state == DraftState::Waiting, "This draft is no longer waiting.");
    ensure!(d.hash == seen, "This draft changed after you opened it. Read it again.");
    Ok(d)
}
