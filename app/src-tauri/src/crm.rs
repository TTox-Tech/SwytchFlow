// The CRM screens: records, history, and the drafts a person decides on.
use super::*;
use std::collections::BTreeMap;
use swytchflow_core::crm::{self, Action, Activity, ActivityInput, Agenda, Alike, Bulk, By, Column, Company, CompanyCard, CompanyInput, CompanyRow, Contact, ContactCard, ContactInput, ContactRow, Deal, DealCard, DealInput, DealRow, Draft, DraftRow, DraftState, Event, Field, FieldInput, FieldKind, Finished, Forecast, Hit, Home, How, ImportCounts, ImportLook, ListQuery, Moment, Note, Notice, Page, Part, Pipeline, StageInput, Task, TaskChange, TaskInput, Template, View as SavedView, ViewInput};

fn open() -> R<crm::Crm> {
    crm::Crm::open(&local_dir()?).map_err(e)
}

/// The most deals a board shows in one column. The count and the total are of all of them.
const COLUMN: usize = 50;

#[derive(Serialize)]
pub(crate) struct View {
    #[serde(flatten)]
    home: Home,
    notices: Vec<Notice>,
    templates: &'static [Template],
    currencies: [&'static str; 3],
}

#[tauri::command]
pub(crate) async fn crm_home() -> R<View> {
    blocking(|| {
        let c = open()?;
        let view = View { home: c.home().map_err(e)?, notices: c.notices().map_err(e)?, templates: crm::templates(), currencies: crm::CURRENCIES };
        live::remind_from_now_on();
        Ok(view)
    })
    .await
}

#[tauri::command]
pub(crate) async fn crm_contacts(query: ListQuery) -> R<Page<ContactRow>> {
    blocking(move || open()?.contacts(&query).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_deals(query: ListQuery) -> R<Page<DealRow>> {
    blocking(move || open()?.deals(&query).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn contact_card(id: String) -> R<ContactCard> {
    blocking(move || open()?.contact_card(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_board(pipeline: String) -> R<Vec<Column>> {
    blocking(move || open()?.board(&pipeline, COLUMN).map_err(e)).await
}

/// The newest drafts that no longer wait for anybody.
#[tauri::command]
pub(crate) async fn past_drafts() -> R<Vec<DraftRow>> {
    blocking(|| open()?.past_drafts(30).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn set_business(name: String, template: String, currency: String) -> R<()> {
    blocking(move || open()?.set_business(&name, &template, &currency).map_err(e)).await
}

/// Add a custom field to a kind of record, or change the one with this id.
#[tauri::command]
pub(crate) async fn save_field(id: Option<String>, on: String, kind: FieldKind, input: FieldInput) -> R<Field> {
    blocking(move || {
        let mut c = open()?;
        match id {
            Some(id) => c.update_field(&id, &input),
            None => c.add_field(&on, kind, &input),
        }
        .map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn save_pipeline(id: Option<String>, name: String) -> R<Pipeline> {
    blocking(move || {
        let mut c = open()?;
        match id {
            Some(id) => c.rename_pipeline(&id, &name),
            None => c.add_pipeline(&name),
        }
        .map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn remove_pipeline(id: String) -> R<()> {
    blocking(move || open()?.remove_pipeline(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn save_stages(pipeline: String, stages: Vec<StageInput>, moves: BTreeMap<String, String>) -> R<()> {
    blocking(move || open()?.set_stages(&pipeline, &stages, &moves).map_err(e)).await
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

/// Change many contacts in one step. Returns how many there were.
#[tauri::command]
pub(crate) async fn update_contacts(ids: Vec<String>, input: Bulk) -> R<usize> {
    blocking(move || open()?.update_contacts(&ids, &input).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn duplicates() -> R<Vec<Alike>> {
    blocking(|| open()?.duplicates().map_err(e)).await
}

#[tauri::command]
pub(crate) async fn merge_contacts(keep: String, gone: String, take: Vec<String>) -> R<Contact> {
    blocking(move || open()?.merge_contacts(&keep, &gone, &take).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_companies(query: ListQuery) -> R<Page<CompanyRow>> {
    blocking(move || open()?.companies(&query).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn company_card(id: String) -> R<CompanyCard> {
    blocking(move || open()?.company_card(&id).map_err(e)).await
}

/// Add a company, or change the one with this id.
#[tauri::command]
pub(crate) async fn save_company(id: Option<String>, input: CompanyInput) -> R<Company> {
    blocking(move || {
        let mut c = open()?;
        match id {
            Some(id) => c.update_company(&id, &input),
            None => c.add_company(&input),
        }
        .map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn delete_company(id: String) -> R<()> {
    blocking(move || open()?.delete_company(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_views(on: String) -> R<Vec<SavedView>> {
    blocking(move || open()?.views(&on).map_err(e)).await
}

/// Save a new view of a kind of record, or change the one with this id.
#[tauri::command]
pub(crate) async fn save_view(id: Option<String>, on: String, input: ViewInput) -> R<SavedView> {
    blocking(move || {
        let mut c = open()?;
        match id {
            Some(id) => c.update_view(&id, input),
            None => c.add_view(&on, input),
        }
        .map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn delete_view(id: String) -> R<()> {
    blocking(move || open()?.remove_view(&id).map_err(e)).await
}

/// A few records of every kind that contain what was typed.
#[tauri::command]
pub(crate) async fn crm_search(words: String) -> R<Vec<Hit>> {
    blocking(move || open()?.search(&words, 5).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn deal_card(id: String) -> R<DealCard> {
    blocking(move || open()?.deal_card(&id).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_forecast(pipeline: String) -> R<Forecast> {
    blocking(move || open()?.forecast(&pipeline).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn link_person(deal: String, contact: String, role: String) -> R<Part> {
    blocking(move || open()?.link_person(&deal, &contact, &role).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn unlink_person(id: String) -> R<()> {
    blocking(move || open()?.unlink_person(&id).map_err(e)).await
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
pub(crate) async fn change_task(id: String, change: TaskChange) -> R<Task> {
    blocking(move || open()?.change_task(By::Person, &id, &change).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn finish_task(id: String, done: bool) -> R<Finished> {
    blocking(move || open()?.finish_task(By::Person, &id, done).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn add_note(contact_id: String, deal_id: Option<String>, text: String) -> R<Note> {
    blocking(move || open()?.add_note(By::Person, &contact_id, deal_id.as_deref(), &text).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn add_activity(input: ActivityInput) -> R<Activity> {
    blocking(move || open()?.add_activity(By::Person, &input).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn move_activity(id: String, at: String) -> R<Activity> {
    blocking(move || open()?.move_activity(By::Person, &id, &at).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_agenda(from: String, to: String) -> R<Agenda> {
    blocking(move || open()?.agenda(&from, &to).map_err(e)).await
}

/// The person opened the list of reminders.
#[tauri::command]
pub(crate) async fn see_notices() -> R<()> {
    blocking(|| open()?.see_notices().map_err(e)).await
}

#[tauri::command]
pub(crate) async fn contact_timeline(id: String, after: Option<String>) -> R<Page<Moment>> {
    blocking(move || open()?.contact_timeline(&id, after.as_deref(), 30).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn deal_timeline(id: String, after: Option<String>) -> R<Page<Moment>> {
    blocking(move || open()?.deal_timeline(&id, after.as_deref(), 30).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn crm_history(limit: usize) -> R<Vec<Event>> {
    blocking(move || open()?.history(limit.min(500)).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn undo_change(seq: i64) -> R<String> {
    blocking(move || open()?.undo(seq).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn draft_email(contact_id: String, deal_id: Option<String>, subject: String, body: String, marketing: bool) -> R<Draft> {
    blocking(move || open()?.draft_email(By::Person, &contact_id, deal_id.as_deref(), &subject, &body, marketing).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn draft_meeting(contact_id: String, deal_id: Option<String>, title: String, starts: String, minutes: u32) -> R<Draft> {
    blocking(move || open()?.draft_meeting(By::Person, &contact_id, deal_id.as_deref(), &title, &starts, minutes).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn edit_draft(id: String, seen: String, action: Action) -> R<Draft> {
    blocking(move || open()?.edit_draft(&id, &seen, &action).map_err(e)).await
}

#[tauri::command]
pub(crate) async fn renew_draft(id: String) -> R<Draft> {
    blocking(move || open()?.renew_draft(&id).map_err(e)).await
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
        let draft = c.draft(&id).map_err(e)?;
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

/// A new file in the Downloads folder: "SwytchFlow contacts 2026-12-28T19-05-11.csv".
fn download(app: &tauri::AppHandle, what: &str, kind: &str) -> R<std::path::PathBuf> {
    let dir = app.path().download_dir().or_else(|_| app.path().home_dir()).map_err(e)?;
    let at = swytchflow_core::audit::now().replace(':', "-");
    Ok(dir.join(format!("SwytchFlow {what} {}.{kind}", at.trim_end_matches('Z'))))
}

fn save(app: &tauri::AppHandle, what: &str, kind: &str, data: &[u8]) -> R<String> {
    let file = download(app, what, kind)?;
    swytchflow_core::files::write(&file, data).map_err(e)?;
    Ok(file.display().to_string())
}

/// What a person chose about the file they are importing.
#[derive(serde::Deserialize)]
struct Chosen {
    name: String,
    sheet: Option<String>,
    how: Option<How>,
}

/// The body is the choices as one line of JSON, a line break, and the file.
fn import_body(request: &tauri::ipc::Request<'_>) -> R<Vec<u8>> {
    let tauri::ipc::InvokeBody::Raw(body) = request.body() else { return Err(e("Choose a file.")) };
    Ok(body.clone())
}

fn chosen(body: &[u8]) -> R<(Chosen, swytchflow_core::sheet::Sheet)> {
    let (words, file) = split(body).ok_or_else(|| e("Choose a file."))?;
    let c: Chosen = serde_json::from_str(words).map_err(e)?;
    let sheet = swytchflow_core::sheet::read(file, c.sheet.as_deref()).map_err(e)?;
    Ok((c, sheet))
}

#[tauri::command]
pub(crate) async fn look_at_import(request: tauri::ipc::Request<'_>) -> R<ImportLook> {
    let body = import_body(&request)?;
    blocking(move || {
        let (c, sheet) = chosen(&body)?;
        open()?.look_at_import(&sheet, c.how).map_err(e)
    })
    .await
}

#[tauri::command]
pub(crate) async fn import_records(request: tauri::ipc::Request<'_>) -> R<ImportCounts> {
    let body = import_body(&request)?;
    blocking(move || {
        let (c, sheet) = chosen(&body)?;
        let how = c.how.ok_or_else(|| e("Look at the file first."))?;
        open()?.import(&sheet, &how, &c.name).map_err(e)
    })
    .await
}

/// Save what was left out of an import, as a list to work through.
#[tauri::command]
pub(crate) async fn save_report(app: tauri::AppHandle, rows: Vec<Vec<String>>) -> R<String> {
    blocking(move || save(&app, "import report", "csv", swytchflow_core::sheet::write(rows).as_bytes())).await
}

#[tauri::command]
pub(crate) async fn export_list(app: tauri::AppHandle, on: String, query: ListQuery) -> R<String> {
    blocking(move || {
        let list = open()?.export(&on, &query).map_err(e)?;
        save(&app, match on.as_str() { "contact" => "contacts", "company" => "companies", _ => "deals" }, "csv", list.as_bytes())
    })
    .await
}

#[tauri::command]
pub(crate) async fn export_all(app: tauri::AppHandle) -> R<String> {
    blocking(move || save(&app, "export", "zip", &open()?.export_all().map_err(e)?)).await
}

#[tauri::command]
pub(crate) async fn add_samples() -> R<()> {
    blocking(|| open()?.add_samples().map_err(e)).await
}

#[tauri::command]
pub(crate) async fn clear_samples() -> R<()> {
    blocking(|| open()?.clear_samples().map_err(e)).await
}

/// Save a backup in the Downloads folder and say where it is.
#[tauri::command]
pub(crate) async fn back_up(app: tauri::AppHandle, passphrase: String) -> R<String> {
    blocking(move || {
        let file = download(&app, "backup", "swytchflow")?;
        open()?.back_up(&file, &passphrase).map_err(e)?;
        Ok(file.display().to_string())
    })
    .await
}

/// The body is the passphrase, a line break, and the chosen file: a file is too large for JSON.
#[tauri::command]
pub(crate) async fn restore_backup(request: tauri::ipc::Request<'_>) -> R<()> {
    let tauri::ipc::InvokeBody::Raw(body) = request.body() else { return Err(e("Choose a backup file.")) };
    let body = body.clone();
    blocking(move || {
        let (passphrase, file) = split(&body).ok_or_else(|| e("Choose a backup file."))?;
        crm::Crm::restore(&local_dir()?, file, passphrase).map_err(e)
    })
    .await
}

fn split(body: &[u8]) -> Option<(&str, &[u8])> {
    let at = body.iter().position(|b| *b == b'\n')?;
    Some((std::str::from_utf8(&body[..at]).ok()?, &body[at + 1..]))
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
    #[test]
    fn first_run_without_a_sidecar_opens_local_records() {
        // Keep the temporary home and key separate from every other test.
        const CHILD: &str = "SF_TEST_LOCAL_ONLY";
        if std::env::var_os(CHILD).is_some() {
            let mut crm = super::open().unwrap();
            assert!(crm.home().unwrap().business.is_none());
            crm.set_business("Sample", "agency", "INR").unwrap();
            drop(crm);
            assert_eq!(super::open().unwrap().home().unwrap().business.unwrap().name, "Sample");
            return;
        }
        let dir = std::env::temp_dir().join(format!("sf-local-{}", swytchflow_core::files::new_id()));
        std::fs::create_dir(&dir).unwrap();
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "crm::tests::first_run_without_a_sidecar_opens_local_records"])
            .env(CHILD, "1")
            .env("SWYTCHFLOW_HOME", &dir)
            .env("SWYTCHFLOW_PASSPHRASE", "temporary test business")
            .env_remove("SWYTCHFLOW_SWY")
            .env("PATH", &dir)
            .status().unwrap();
        assert!(result.success());
        assert!(dir.join(swytchflow_core::crm::FILE).is_file());
    }

    #[test]
    fn a_restore_splits_the_passphrase_from_the_file() {
        assert_eq!(super::split("pässword one\n\0\n\u{1}".as_bytes()), Some(("pässword one", &b"\0\n\x01"[..])));
        assert_eq!(super::split(b"no line break"), None);
        assert_eq!(super::split(b"\xff\nfile"), None);
    }
}
