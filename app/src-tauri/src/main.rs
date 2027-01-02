// SwytchFlow desktop app. The window only calls the commands below; all logic is in
// swytchflow-core. Secrets never reach the webview.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod account;
mod assistant;
mod assistant_setup;
mod chat;
mod crm;
mod live;
mod records;
mod updates;
use account::*;
use serde::Serialize;
use std::collections::HashMap;
use std::sync::Mutex;
use swytchflow_core::{agent, vault, Ctx};
use tauri::Manager;

type R<T> = Result<T, String>;
/// Every error the window shows carries its code and fix when the catalogue knows it. A message can
/// name a contact, so the log gets only the code.
fn e<E: std::fmt::Display>(x: E) -> String {
    let msg = swytchflow_core::errors::explain(&format!("{x:#}"));
    swytchflow_core::applog::warn(format!("command failed ({})", swytchflow_core::errors::code(&msg).unwrap_or("no code")));
    msg
}

/// Commands run on this runtime. Tokio gives it one worker per CPU, and the demo VM has one
/// CPU: a single command that blocks (a model reply can take minutes) then held the only
/// worker, and every other command, including the ones behind each screen, waited behind it.
/// A floor of workers keeps the window usable; long calls also go to the blocking pool.
const MIN_WORKERS: usize = 4;

fn runtime() -> std::io::Result<tokio::runtime::Runtime> {
    let cpus = std::thread::available_parallelism().map_or(1, |n| n.get());
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(cpus.max(MIN_WORKERS))
        .thread_name("swytchflow-cmd")
        .enable_all()
        .build()
}

/// Run blocking work (model calls, `swy`, the CRM) on the blocking pool, never on a worker.
pub(crate) async fn blocking<T: Send + 'static>(work: impl FnOnce() -> R<T> + Send + 'static) -> R<T> {
    tauri::async_runtime::spawn_blocking(work).await.map_err(e)?
}
// Local records, reminders and setup must work even if the connector is absent.
fn local_dir() -> R<std::path::PathBuf> {
    Ctx::local_dir().map_err(e)
}

fn ctx() -> R<Ctx> {
    Ctx::open().map_err(e)
}
// Xvnc runs without a window manager. React to server geometry, never to
// window resize events, so a viewer resize cannot feed back into itself.
#[cfg(target_os = "linux")]
fn fit_vnc(window: gtk::ApplicationWindow) {
    use gtk::prelude::*;
    let Some(screen) = GtkWindowExt::screen(&window) else { return };
    let weak = window.downgrade();
    let fit = move |screen: &gtk::gdk::Screen| {
        let Some(window) = weak.upgrade() else { return };
        if let Some(monitor) = screen.display().monitor(0) {
            let bounds = monitor.geometry();
            window.move_(bounds.x(), bounds.y());
            window.resize(bounds.width(), bounds.height());
        }
    };
    fit(&screen);
    screen.connect_size_changed(fit);
}

fn main() {
    // The agent sandbox runs this program inside itself (see core::jail).
    #[cfg(unix)]
    swytchflow_core::jail::helper_main();
    swytchflow_core::applog::set_source(match std::env::args().nth(1).as_deref() {
        Some("mcp") => "mcp",
        _ => "app",
    });
    // Agentic mode: Hermes starts this binary as its only tool server. With --socket it is
    // only a bridge to the tools this app already serves; it opens no state of its own.
    #[cfg(unix)]
    if std::env::args().nth(1).as_deref() == Some("mcp") && std::env::args().nth(2).as_deref() == Some("--socket") {
        let socket = std::path::PathBuf::from(std::env::args_os().nth(3).unwrap_or_default());
        if let Err(err) = swytchflow_core::sandbox::check_socket(&socket).and_then(|()| swytchflow_core::sandbox::bridge(&socket)) {
            eprintln!("{err:#}");
            std::process::exit(1);
        }
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        if let Err(err) = swytchflow_core::mcp::serve(std::io::stdin().lock(), std::io::stdout().lock()) {
            eprintln!("{err:#}");
            std::process::exit(1);
        }
        return;
    }
    // Before the window can approve anything.
    crm::recover();
    let commands = runtime().expect("start the command runtime");
    tauri::async_runtime::set(commands.handle().clone());
    tauri::Builder::default()
        .manage(updates::Found::default())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|_app| {
            live::watch(_app.handle().clone());
            live::remind();
            #[cfg(target_os = "linux")]
            if std::env::var("SWYTCHFLOW_FIT_VNC").as_deref() == Ok("1") {
                use tauri::Manager;
                if let Some(main) = _app.get_webview_window("main") {
                    fit_vnc(main.gtk_window()?);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            crm::crm_home, crm::crm_contacts, crm::crm_deals, crm::contact_card, crm::crm_board, crm::past_drafts, crm::set_business, crm::save_field, crm::save_pipeline, crm::remove_pipeline, crm::save_stages, crm::crm_companies, crm::company_card, crm::save_company, crm::delete_company, crm::crm_views, crm::save_view, crm::delete_view, crm::crm_search, crm::deal_card, crm::crm_forecast, crm::deal_timeline, crm::link_person, crm::unlink_person,
            crm::update_contacts, crm::duplicates, crm::merge_contacts, crm::save_contact, crm::delete_contact, crm::save_deal, crm::delete_deal, crm::add_task, crm::change_task, crm::finish_task, crm::move_activity, crm::crm_agenda, crm::see_notices, crm::draft_meeting,
            crm::add_note, crm::add_activity, crm::contact_timeline, crm::crm_history, crm::undo_change, crm::draft_email, crm::edit_draft, crm::renew_draft, crm::reject_draft, crm::settle_draft, crm::approve_draft, crm::back_up, crm::restore_backup,
            crm::look_at_import, crm::import_records, crm::save_report, crm::export_list, crm::export_all, crm::add_samples, crm::clear_samples,
            account::install_swytchcode, account::has_token, account::clear_token, account::swytchcode_login, account::swytchcode_session, account::swytchcode_logout, account::keep_sign_in,
            account::setup, account::workspaces, account::check_workspace, account::change_workspace, account::replace_policy_pack,
            assistant::agent_port_open, assistant::agent_key_status, assistant::save_agent_key, assistant::forget_agent_key, assistant::test_agent,
            assistant_setup::start_hermes, assistant_setup::hermes_status, assistant_setup::stop_hermes, assistant_setup::hermes_sign_in, assistant_setup::save_gemini_key,
            assistant_setup::gemini_key_status, assistant_setup::forget_gemini_key, assistant_setup::assistant_programs, assistant_setup::assistant_cli, assistant_setup::assistant_install,
            chat::agent_chat, chat::chat_list, chat::chat_open, chat::chat_note, chat::chat_delete, chat::chat_rename, chat::chat_stop,
            live::app_settings, live::save_app_settings, live::save_reminders, live::test_reminder, live::readiness,
            records::doctor, records::settings_info, records::swytchcode_usage, records::export_diagnostics,
            updates::updates_offered, updates::update_check, updates::update_install
        ])
        .build(tauri::generate_context!())
        .expect("failed to start SwytchFlow")
        .run(|_, event| {
            // A gateway started by this app must not outlive it.
            if let tauri::RunEvent::Exit = event {
                assistant_setup::stop_gateway();
            }
        });
}

#[cfg(test)]
mod tests {
    /// Every async command runs its work through `blocking`, so slow swy, database, keychain
    /// or file work can't use up the command workers either. Sync commands run on the window's
    /// main thread, so only instant ones may stay sync.
    #[test]
    fn commands_never_block_the_window() {
        const SYNC_OK: &[&str] = &["assistant_cli"];
        for src in [include_str!("account.rs"), include_str!("assistant.rs"), include_str!("assistant_setup.rs"), include_str!("chat.rs"), include_str!("crm.rs"), include_str!("live.rs"), include_str!("records.rs"), include_str!("updates.rs")] {
            for (at, _) in src.match_indices("#[tauri::command]\n") {
                let rest = &src[at..];
                let head = rest.lines().nth(1).unwrap();
                let name = head.split("fn ").nth(1).unwrap().split('(').next().unwrap();
                let body = &rest[..rest.find("\n}\n").unwrap()];
                if head.contains("async fn") {
                    assert!(body.contains("blocking("), "{name} must run its work through blocking()");
                } else {
                    assert!(SYNC_OK.contains(&name), "{name} runs on the main thread; make it async with blocking()");
                }
            }
        }
    }

    // F-88: on a one-CPU machine a chat turn that blocked its worker froze every other command.
    // Here one task blocks a worker until a second task runs; with a single worker it never would.
    #[test]
    fn a_blocked_command_does_not_stall_the_others() {
        let rt = super::runtime().unwrap();
        assert!(rt.metrics().num_workers() >= super::MIN_WORKERS);
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let stuck = rt.spawn(async move { rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok() });
        std::thread::sleep(std::time::Duration::from_millis(50));
        rt.spawn(async move { tx.send(()).unwrap() });
        assert!(rt.block_on(stuck).unwrap(), "second command waited behind the blocked one");
    }

    /// The command runtime as Tauri's own, as in `main`. It can be set only once per process.
    pub(crate) fn commands() -> &'static tokio::runtime::Runtime {
        static COMMANDS: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
        COMMANDS.get_or_init(|| {
            let rt = super::runtime().unwrap();
            tauri::async_runtime::set(rt.handle().clone());
            rt
        })
    }

    // More slow calls than workers must all run at once: they live on the blocking pool.
    #[test]
    fn slow_work_runs_off_the_command_workers() {
        use std::sync::{atomic::{AtomicUsize, Ordering}, Arc};
        let rt = commands();
        let n = rt.metrics().num_workers() + 1;
        let started = Arc::new(AtomicUsize::new(0));
        let calls: Vec<_> = (0..n).map(|_| {
            let started = started.clone();
            rt.spawn(super::blocking(move || {
                started.fetch_add(1, Ordering::SeqCst);
                let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
                while started.load(Ordering::SeqCst) < n && std::time::Instant::now() < until {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                Ok(started.load(Ordering::SeqCst) >= n)
            }))
        }).collect();
        for call in calls {
            assert!(rt.block_on(call).unwrap().unwrap(), "slow calls queued behind each other");
        }
    }
    #[test]
    fn manual_override_takes_priority_over_demo_relay() {
        for demo in [false, true] {
            for relay in [false, true] {
                assert!(super::use_private_link(true, demo, relay));
            }
        }
        assert!(!super::use_private_link(false, false, false));
        assert!(!super::use_private_link(false, false, true));
        assert!(super::use_private_link(false, true, false));
        assert!(!super::use_private_link(false, true, true));
    }

    #[cfg(unix)]
    #[test]
    fn a_pipe_nobody_reads_is_not_a_listener() {
        let dir = std::env::temp_dir().join(format!("sd-relay-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pipe = dir.join("requests");
        assert!(!super::listening(&pipe));
        assert!(std::process::Command::new("mkfifo").arg(&pipe).status().unwrap().success());
        assert!(!super::listening(&pipe), "left behind by a killed client");
        let reader = std::fs::OpenOptions::new().read(true).write(true).open(&pipe).unwrap();
        assert!(super::listening(&pipe));
        drop(reader);
        std::fs::write(dir.join("plain"), "").unwrap();
        assert!(!super::listening(&dir.join("plain")));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn browser_handoff_uses_one_channel() {
        let manual = super::browser_handoff("private".into(), true, |_| panic!("manual mode must not dispatch"));
        assert_eq!(manual.unwrap().as_deref(), Some("private"));
        let mut sent = false;
        let auto = super::browser_handoff("private".into(), false, |_| { sent = true; Ok(()) });
        assert!(sent && auto.unwrap().is_none());
        let failure = super::browser_handoff("private".into(), false, |_| anyhow::bail!("private"));
        assert_eq!(failure.unwrap_err(), "Browser launch failed.");
    }

    #[test]
    fn workspace_is_a_single_name_and_never_a_flag() {
        assert!(super::validate_workspace("my-drive").is_ok());
        for bad in ["", " --create", "--create", "one\ntwo", "work\0space"] {
            assert!(super::validate_workspace(bad).is_err());
        }
    }

    #[test]
    fn keys_are_optional_and_errors_do_not_echo_input() {
        assert_eq!(super::candidate_key(None).unwrap(), None);
        assert_eq!(super::candidate_key(Some(" abcdefgh ")).unwrap(), Some("abcdefgh"));
        for bad in ["short", "secret value", "secret\0value"] {
            assert_eq!(super::candidate_key(Some(bad)).unwrap_err(), "Check the API key format.");
        }
    }
}
