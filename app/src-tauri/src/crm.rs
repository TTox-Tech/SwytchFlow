// The CRM screens: records, history, and the drafts a person decides on.
use super::*;
use std::collections::BTreeMap;
use swytchflow_core::crm::{self, Action, Business, By, Company, Contact, ContactInput, Deal, DealInput, Draft, DraftState, Event, Note, Summary, Task, TaskInput, Template};

fn open() -> R<crm::Crm> {
    ctx()?.crm().map_err(e)
}

/// Everything the first screen, the lists and the board show. One read, so they agree.
#[derive(Serialize)]
pub(crate) struct View {
    business: Option<Business>,
    templates: &'static [Template],
    currencies: [&'static str; 3],
    summary: Summary,
    contacts: Vec<Contact>,
    companies: Vec<Company>,
    deals: Vec<Deal>,
    tasks: Vec<Task>,
    drafts: Vec<Draft>,
}

#[tauri::command]
pub(crate) async fn crm_view() -> R<View> {
    blocking(|| {
        let c = open()?;
        Ok(View {
            business: c.business().map_err(e)?,
            templates: crm::templates(),
            currencies: crm::CURRENCIES,
            summary: c.summary().map_err(e)?,
            contacts: c.contacts().map_err(e)?,
            companies: c.companies().map_err(e)?,
            deals: c.deals().map_err(e)?,
            tasks: c.tasks().map_err(e)?,
            drafts: c.drafts().map_err(e)?,
        })
    })
    .await
}

#[tauri::command]
pub(crate) async fn set_business(name: String, template: String, currency: String) -> R<()> {
    blocking(move || {
        let business = Business::from_template(&name, &template, &currency).map_err(e)?;
        open()?.set_business(business).map_err(e)
    })
    .await
}

/// Add a contact, or change the one with this id.
#[tauri::command]
pub(crate) async fn save_contact(id: Option<String>, input: ContactInput) -> R<Contact> {
    blocking(move || {
        let mut c = open()?;
        match id {
            Some(id) => c.update_contact(By::Person, &id, &input),
            None => c.add_contact(By::Person, &input),
        }
        .map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn delete_contact(id: String) -> R<()> {
    blocking(move || open()?.delete_contact(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn save_deal(id: Option<String>, input: DealInput) -> R<Deal> {
    blocking(move || {
        let mut c = open()?;
        match id {
            Some(id) => c.update_deal(By::Person, &id, &input),
            None => c.add_deal(By::Person, &input),
        }
        .map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn delete_deal(id: String) -> R<()> {
    blocking(move || open()?.delete_deal(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn add_task(input: TaskInput) -> R<Task> {
    blocking(move || open()?.add_task(By::Person, &input).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn finish_task(id: String, done: bool) -> R<Task> {
    blocking(move || open()?.finish_task(By::Person, &id, done).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn contact_notes(id: String) -> R<Vec<Note>> {
    blocking(move || open()?.notes(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn add_note(contact_id: String, deal_id: Option<String>, text: String) -> R<Note> {
    blocking(move || open()?.add_note(By::Person, &contact_id, deal_id.as_deref(), &text).map_err(e)).await
}

/// One line of the history: what happened, not the records themselves.
#[derive(Serialize)]
pub(crate) struct Change {
    seq: i64,
    at: String,
    by: By,
    what: String,
    undone: bool,
}

#[tauri::command]
pub(crate) async fn crm_history(limit: usize) -> R<Vec<Change>> {
    blocking(move || Ok(changes(open()?.history(limit.min(500)).map_err(e)?))).await
}

/// An undo is always newer than what it took back, so one page of the history knows its own.
fn changes(events: Vec<Event>) -> Vec<Change> {
    let undone: BTreeMap<i64, i64> = events.iter().filter_map(|x| Some((x.undoes?, x.seq))).collect();
    events.into_iter().map(|x| Change { undone: undone.contains_key(&x.seq), seq: x.seq, at: x.at, by: x.by, what: x.what }).collect()
}

#[tauri::command]
pub(crate) async fn undo_change(seq: i64) -> R<String> {
    blocking(move || open()?.undo(seq).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn draft_email(contact_id: String, deal_id: Option<String>, subject: String, body: String) -> R<Draft> {
    blocking(move || open()?.draft_email(By::Person, &contact_id, deal_id.as_deref(), &subject, &body).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn edit_draft(id: String, seen: String, action: Action) -> R<Draft> {
    blocking(move || open()?.edit_draft(&id, &seen, &action).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn reject_draft(id: String) -> R<Draft> {
    blocking(move || open()?.reject_draft(By::Person, &id).map_err(e)).await
}

/// The person looked in their mailbox or calendar and says whether it went out.
#[tauri::command]
pub(crate) async fn settle_draft(id: String, went_out: bool) -> R<Draft> {
    blocking(move || open()?.settle_draft(&id, went_out).map_err(e)).await
}

/// Approve exactly what the window showed (`seen` is its hash). This version has no app connected,
/// so it stops here, before the draft changes in any way.
#[tauri::command]
pub(crate) async fn approve_draft(id: String, seen: String) -> R<Draft> {
    blocking(move || {
        let c = open()?;
        let draft = c.drafts().map_err(e)?.into_iter().find(|d| d.id == id).ok_or("That draft is gone.")?;
        if draft.state != DraftState::Waiting || draft.hash != seen {
            return Err(e("This draft changed after you opened it. Read it again."));
        }
        Err(e(match draft.action {
            Action::Email { .. } => "Gmail is not connected yet.",
            Action::Meeting { .. } => "Google Calendar is not connected yet.",
        }))
    })
    .await
}

/// Run once at the start: a draft that was on its way when the app stopped needs a person.
pub(crate) fn recover() {
    match open().and_then(|mut c| c.recover_drafts().map_err(e)) {
        Ok(0) => {}
        Ok(n) => swytchflow_core::applog::warn(format!("{n} drafts were being sent when the app stopped")),
        Err(_) => {} // `e` logged it, and the window shows it on the first screen
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_history_marks_what_was_taken_back() {
        let event = |seq, undoes| Event { seq, at: String::new(), by: By::Agent, what: "x".into(), changes: vec![], undoes };
        let marks: Vec<_> = changes(vec![event(3, Some(1)), event(2, None), event(1, None)]).into_iter().map(|c| (c.seq, c.undone)).collect();
        assert_eq!(marks, [(3, false), (2, false), (1, true)]);
    }
}
