// Settings, readiness and pushed events.
//
// The app watches the CRM file and the settings and tells the window when one changes ("crm-changed"),
// because the assistant works in the same CRM. It also says when the agent comes up or goes away
// ("agent-health").
use super::{blocking, local_dir, e, R};
use std::sync::atomic::{AtomicBool, Ordering};
use swytchflow_core::crm::Reminders;
use swytchflow_core::readiness::{self, AgentState, Readiness};
use swytchflow_core::settings::Settings;
use tauri::Emitter;

#[tauri::command]
pub async fn app_settings() -> R<Settings> {
    blocking(|| Ok(Settings::load(&local_dir()?))).await
}

#[tauri::command]
pub async fn save_app_settings(app: tauri::AppHandle, agent: Option<String>, mode: Option<String>) -> R<Settings> {
    blocking(move || {
        let s = Settings::update(&local_dir()?, agent.as_deref(), mode.as_deref()).map_err(e)?;
        let _ = app.emit("agent-health", readiness::agent_state(&s));
        Ok(s)
    })
    .await
}

#[tauri::command]
pub async fn save_reminders(reminders: Reminders) -> R<Settings> {
    blocking(move || Settings::set_reminders(&local_dir()?, reminders).map_err(e)).await
}

/// Show one now, so the person sees whether this computer lets it through.
#[tauri::command]
pub async fn test_reminder() -> R<()> {
    blocking(|| notify("SwytchFlow", "Reminders look like this.")).await
}

#[tauri::command]
pub async fn readiness() -> R<Readiness> {
    blocking(|| Ok(readiness::check(&local_dir()?))).await
}

/// How often the watched files are compared, and every how many rounds the agent's port is tried.
const TICK: std::time::Duration = std::time::Duration::from_millis(500);
const HEALTH_EVERY: u32 = 6;

/// One thread for the app's lifetime. It only reads file sizes and times, and tries the agent's
/// local port every 3 s (400 ms timeout), so it costs next to nothing on a one-CPU VM.
pub fn watch(app: tauri::AppHandle) {
    std::thread::Builder::new()
        .name("swytchflow-watch".into())
        .spawn(move || {
            let mut last_files = None;
            let mut last_health = None;
            let mut round = 0u32;
            loop {
                if let Ok(dir) = local_dir() {
                    let sig = readiness::signature(&dir);
                    if last_files.is_some_and(|l| l != sig) {
                        let _ = app.emit("crm-changed", ());
                    }
                    last_files = Some(sig);
                    if round == 0 {
                        let state: AgentState = readiness::agent_state(&Settings::load(&dir));
                        if last_health != Some(state) {
                            let _ = app.emit("agent-health", state);
                        }
                        last_health = Some(state);
                    }
                }
                round = (round + 1) % HEALTH_EVERY;
                std::thread::sleep(TICK);
            }
        })
        .expect("start the file watcher");
}

/// Opening the CRM may ask for the keychain. So reminders start after a window has opened it, and
/// stop at the first error until a window opens it again: never a question out of nowhere.
static OPENED: AtomicBool = AtomicBool::new(false);
const REMIND_EVERY: std::time::Duration = std::time::Duration::from_secs(20);

pub fn remind_from_now_on() {
    OPENED.store(true, Ordering::Relaxed);
}

/// One thread for the app's lifetime. A new notice changes the CRM file, so the window hears of it
/// from `watch`.
pub fn remind() {
    std::thread::Builder::new()
        .name("swytchflow-remind".into())
        .spawn(|| loop {
            if OPENED.load(Ordering::Relaxed) && round().is_err() {
                OPENED.store(false, Ordering::Relaxed);
            }
            std::thread::sleep(REMIND_EVERY);
        })
        .expect("start the reminders");
}

fn round() -> R<()> {
    let dir = local_dir()?;
    let rules = Settings::load(&dir).reminders;
    let mut crm = swytchflow_core::crm::Crm::open(&dir).map_err(e)?;
    let now = crm.clock().map_err(e)?;
    let new = crm.remind(&rules, &now).map_err(e)?;
    if rules.desktop && !new.is_empty() {
        let (head, text) = rules.words(&new);
        // A computer without notifications still has the list in the window.
        let _ = notify(&head, &text);
    }
    Ok(())
}

fn notify(head: &str, text: &str) -> R<()> {
    let mut n = notify_rust::Notification::new();
    n.appname("SwytchFlow").summary(head).body(&plain(text));
    #[cfg(target_os = "linux")]
    n.icon("swytchflow-app");
    // Windows shows it for an installed app only, under the name the installer gave it.
    #[cfg(all(windows, not(debug_assertions)))]
    n.app_id("tech.ttox.swytchflow");
    n.show().map(drop).map_err(|_| "This computer did not show it. Check its notification settings.".to_owned())
}

/// Linux desktops read markup in the text, and a title is not ours. Windows takes it as it is.
fn plain(text: &str) -> String {
    if cfg!(target_os = "linux") { text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;") } else { text.to_owned() }
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "linux")]
    #[test]
    fn a_title_cannot_format_a_reminder() {
        assert_eq!(super::plain("<a href=x>Q&A</a>"), "&lt;a href=x&gt;Q&amp;A&lt;/a&gt;");
    }
}
