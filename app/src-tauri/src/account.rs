// Signing in to Swytchcode, its workspace, and the rule pack.
use super::*;

pub(crate) fn token_saved() -> bool {
    vault::secret_get("swytchcode-token").ok().flatten().is_some()
}

#[tauri::command]
pub(crate) async fn has_token() -> R<bool> {
    blocking(|| Ok(token_saved())).await
}

/// Forgets the saved key, so a browser sign-in (`swy login`) is used instead.
#[tauri::command]
pub(crate) async fn clear_token() -> R<()> {
    blocking(|| vault::secret_delete("swytchcode-token").map_err(e)).await
}

/// Repair only the private copy. A broken developer override needs its owner's attention.
#[tauri::command]
pub(crate) async fn install_swytchcode() -> R<()> {
    blocking(|| {
        if std::env::var_os("SWYTCHFLOW_SWY").is_some() {
            return Err("An administrator selected a specific Swytchcode program.".into());
        }
        if swytchflow_core::diagnostics::swy_version().is_some() {
            return Ok(());
        }
        swytchflow_core::swy::Swy::install_private()
            .map_err(|_| "Could not verify and install Swytchcode.".to_string())
    }).await
}

/// No pending login means the device already has a session.
#[derive(Serialize)]
pub(crate) struct PendingLogin {
    manual: Option<String>,
}

#[tauri::command]
pub(crate) async fn swytchcode_login() -> R<Option<PendingLogin>> {
    blocking(move || {
        let Some(link) = ctx()?.swy.login_start().map_err(e)? else { return Ok(None) };
        let manual = browser_handoff(link, manual_provider_login(), swytchflow_core::open_in_browser)?;
        Ok(Some(PendingLogin { manual }))
    })
    .await
}

/// The Swytchcode account this device is signed in to with `swy login`, if any.
#[tauri::command]
pub(crate) async fn swytchcode_session() -> R<Option<String>> {
    blocking(move || {
        chat::forget_owner();
        Ok(ctx()?.swy.session())
    })
    .await
}

/// Returns the account's workspaces when the person has to choose one: nothing is set up or saved
/// then, and the call comes again with the choice.
#[tauri::command]
pub(crate) async fn setup(token: Option<String>, workspace_name: Option<String>, create: Option<bool>) -> R<Option<Vec<String>>> {
    blocking(move || {
        chat::forget_owner();
        let mut c = ctx()?;
        let _lease = swytchflow_core::lease::Lease::take(&c.data_dir).map_err(e)?;
        c.swy.check_existing_pack(swytchflow_core::POLICIES).map_err(|_| "Policy pack differs. The installed policy pack is from another SwytchFlow version or was edited. No rules replaced.".to_string())?;
        let candidate = candidate_key(token.as_deref())?;
        if let Some(t) = candidate {
            c.swy.token = Some(t.into());
        }
        if let Some(all) = link(&c, workspace_name.as_deref(), create.unwrap_or(false))? {
            return Ok(Some(all));
        }
        c.swy.ensure_project(swytchflow_core::POLICIES)
            .map_err(|_| "Project setup failed. Check access and network.")?;
        c.swy.validate_policy().map_err(e)?;
        if !ready(&c) {
            return Err("Check the project workspace and rule files.".into());
        }
        if c.swy.token.is_some() || environment_key() {
            c.swy.run(&["auth", "status"])
                .map_err(|_| "Swytchcode refused the key. Check the workspace key, plan and network. No new key saved.")?;
        }
        if let Some(t) = candidate {
            vault::secret_set("swytchcode-token", t).map_err(|_| "Unlock credential storage and retry.")?;
            // One sign-in at a time. If this fails, the window finds both and asks which to keep.
            if c.swy.session().is_some() && c.swy.logout().is_err() {
                swytchflow_core::applog::warn("the browser sign-in stayed after a key was saved");
            }
        }
        Ok(None)
    })
    .await
}

/// "Not you?": end the Swytchcode browser session on this device. A saved key is kept;
/// forget it separately.
#[tauri::command]
pub(crate) async fn swytchcode_logout() -> R<()> {
    blocking(move || {
        chat::forget_owner();
        let c = ctx()?;
        let _lease = swytchflow_core::lease::Lease::take(&c.data_dir).map_err(e)?;
        if c.swy.session().is_some() {
            c.swy.logout().map_err(e)?;
        }
        Ok(())
    })
    .await
}

/// Both a key and a browser sign-in were found: keep the one the person chose.
#[tauri::command]
pub(crate) async fn keep_sign_in(keep: swytchflow_core::SignIn) -> R<()> {
    blocking(move || {
        ctx()?.keep_sign_in(keep).map_err(e)?;
        chat::forget_owner();
        Ok(())
    })
    .await
}

/// Point the project at a workspace of the account in use (F-234). Some(names) when the person has
/// to choose. The reasons are our own words, so the window may show them.
fn link(c: &Ctx, pick: Option<&str>, create: bool) -> R<Option<Vec<String>>> {
    use swytchflow_core::workspaces::Linked;
    if let Some(name) = pick {
        validate_workspace(name)?;
    }
    match c.link_workspace(pick, create) {
        Ok(Linked::Choose(all)) => Ok(Some(all)),
        Ok(_) => Ok(None),
        Err(why) => {
            swytchflow_core::applog::warn(format!("the workspace was not set: {why}"));
            let why = why.to_string();
            Err(if ["Swytchcode refused", "Swytchcode can't be reached", "Not signed in", "Your Swytchcode account has no"].iter().any(|s| why.starts_with(s)) {
                format!("Workspace selection failed. {why}")
            } else {
                "Workspace selection failed. The reason is in the app log.".into()
            })
        }
    }
}

#[derive(Serialize)]
pub(crate) struct WorkspaceChoice {
    current: Option<String>,
    names: Vec<String>,
}

/// The workspaces of the Swytchcode account in use, and the one the project names.
#[tauri::command]
pub(crate) async fn workspaces() -> R<WorkspaceChoice> {
    blocking(move || {
        let c = ctx()?;
        let names = c.workspaces().map_err(e)?.into_iter().map(|w| w.name).collect();
        Ok(WorkspaceChoice { current: workspace(&c), names })
    })
    .await
}

/// After a sign-in: the project may still use a workspace of the account before.
#[tauri::command]
pub(crate) async fn check_workspace() -> R<Option<Vec<String>>> {
    blocking(move || {
        let c = ctx()?;
        let _lease = swytchflow_core::lease::Lease::take(&c.data_dir).map_err(e)?;
        link(&c, None, false)
    })
    .await
}

/// Switch this device's project to another workspace of this account (`create` makes a new one),
/// then check the rules. The policy pack is never replaced silently (see setup).
#[tauri::command]
pub(crate) async fn change_workspace(name: String, create: bool) -> R<()> {
    blocking(move || {
        let name = name.trim().to_owned();
        let c = ctx()?;
        let _lease = swytchflow_core::lease::Lease::take(&c.data_dir).map_err(e)?;
        link(&c, Some(&name), create)?;
        c.swy.ensure_project(swytchflow_core::POLICIES)
            .map_err(|_| "Workspace changed, but setup there failed. Open Setup and press Continue.")?;
        Ok(())
    })
    .await
}

/// The person chose to replace a differing pack: back it up, install this build's. Returns
/// the backup file name, if a pack was replaced. Setup runs again afterwards.
#[tauri::command]
pub(crate) async fn replace_policy_pack() -> R<Option<String>> {
    blocking(move || {
        let backup = ctx()?.replace_pack().map_err(|_| "Could not replace the policy pack. Stop active work and retry.")?;
        Ok(backup.and_then(|b| b.file_name().map(|n| n.to_string_lossy().into_owned())))
    })
    .await
}

pub(crate) fn candidate_key(token: Option<&str>) -> R<Option<&str>> {
    let value = token.map(str::trim);
    if value.is_some_and(|t| t.len() < 8 || t.chars().any(|c| c.is_whitespace() || c.is_control())) {
        return Err("Check the API key format.".into());
    }
    Ok(value)
}

pub(crate) fn environment_key() -> bool {
    std::env::var("SWYTCHCODE_TOKEN").is_ok_and(|v| !v.trim().is_empty())
}

pub(crate) fn validate_workspace(name: &str) -> R<()> {
    if name.is_empty() || name.len() > 128 || name.starts_with('-') || name.trim() != name || name.chars().any(char::is_control) {
        return Err("Workspace selection failed. Check the workspace name.".into());
    }
    Ok(())
}

pub(crate) fn workspace(c: &Ctx) -> Option<String> {
    c.workspace()
}

pub(crate) fn ready(c: &Ctx) -> bool {
    workspace(c).is_some()
        && std::fs::read_to_string(c.swy.policy_file("policies.json")).is_ok_and(|s| s == swytchflow_core::POLICIES)
        && swytchflow_core::swy::LIST_FILES.iter().all(|p| c.swy.policy_file(p).is_file())
}

pub(crate) fn browser_handoff(link: String, manual: bool, open: impl FnOnce(&str) -> anyhow::Result<()>) -> R<Option<String>> {
    if manual {
        offer_link(&link);
        return Ok(Some(link));
    }
    open(&link).map_err(|_| "Browser launch failed.")?;
    Ok(None)
}

/// On the demo desktop no client may be listening for links. Copying the link hands it to the
/// viewer: the browser view then opens it, and TigerVNC leaves it ready to paste.
pub(crate) fn offer_link(link: &str) {
    #[cfg(target_os = "linux")]
    if demo_home() {
        let link = link.to_owned();
        gtk::glib::MainContext::default().invoke(move || {
            gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD).set_text(&link);
        });
    }
    let _ = link;
}

pub(crate) fn manual_login() -> bool {
    std::env::var("SWYTCHFLOW_MANUAL_LOGIN").as_deref() == Ok("1")
}

pub(crate) fn manual_provider_login() -> bool {
    use_private_link(manual_login(), demo_home(), relay_present())
}

pub(crate) fn use_private_link(explicit: bool, demo: bool, relay: bool) -> bool {
    explicit || (demo && !relay)
}

pub(crate) fn demo_home() -> bool {
    std::env::var("SWYTCHFLOW_HOME").as_deref() == Ok("/data/swytchflow")
}

/// True while a client is listening for sign-in links. A killed client can leave the pipe behind,
/// and a link written there is lost, so ask the pipe itself: with no reader the open fails.
#[cfg(unix)]
pub(crate) fn listening(pipe: &std::path::Path) -> bool {
    use rustix::fs::{fstat, open, FileType, Mode, OFlags};
    open(pipe, OFlags::WRONLY | OFlags::NONBLOCK | OFlags::NOFOLLOW | OFlags::CLOEXEC, Mode::empty())
        .is_ok_and(|fd| fstat(&fd).is_ok_and(|s| FileType::from_raw_mode(s.st_mode).is_fifo()))
}

pub(crate) fn relay_present() -> bool {
    #[cfg(unix)]
    return listening(std::path::Path::new("/tmp/swytchflow-browser/requests"));
    #[cfg(not(unix))]
    false
}
