// Doctor, settings facts and what can be exported for support.
use super::*;

#[derive(Serialize)]
pub(crate) struct Doctor {
    runtime: String,
    environment: bool,
    workspace: Option<String>,
    configured: bool,
    cli: Option<String>,
    token: bool,
    /// The keychain (or the passphrase file) did not open, so nothing saved can be read.
    locked: bool,
    session: Option<String>,
}

/// Is the Swytchcode CLI there, does the keychain open, and is anyone signed in?
#[tauri::command]
pub(crate) async fn doctor() -> R<Doctor> {
    blocking(|| {
        let cli = swytchflow_core::diagnostics::swy_version();
        let context = ctx().ok();
        let saved = vault::secret_get("swytchcode-token");
        Ok(Doctor {
            configured: context.as_ref().is_some_and(ready),
            cli,
            token: matches!(saved, Ok(Some(_))),
            locked: saved.is_err(),
            session: context.as_ref().and_then(|c| c.swy.session()),
            runtime: format!("{} · {}", std::env::consts::OS, std::env::consts::ARCH),
            environment: environment_key(),
            workspace: context.as_ref().and_then(workspace),
        })
    })
    .await
}

#[derive(Serialize)]
pub(crate) struct SettingsInfo {
    data_dir: String,
    version: &'static str,
}

#[tauri::command]
pub(crate) async fn settings_info() -> R<SettingsInfo> {
    blocking(|| Ok(SettingsInfo { data_dir: ctx()?.data_dir.display().to_string(), version: env!("CARGO_PKG_VERSION") })).await
}

/// Swytchcode calls this month against the plan's limit, for the small indicator. Reads two small
/// files: no swy process and no call.
#[tauri::command]
pub(crate) async fn swytchcode_usage() -> R<swytchflow_core::usage::Meter> {
    blocking(|| Ok(swytchflow_core::usage::meter(&ctx()?.data_dir))).await
}

/// Versions, states and counts for support; nothing personal. Returns the file's path.
#[tauri::command]
pub(crate) async fn export_diagnostics() -> R<String> {
    blocking(move || {
        let c = ctx()?;
        let v = swytchflow_core::diagnostics::collect(&c.data_dir, swytchflow_core::diagnostics::swy_version().as_deref());
        let dir = c.data_dir.join("exports");
        std::fs::create_dir_all(&dir).map_err(e)?;
        let path = dir.join(format!("diagnostics-{}.json", swytchflow_core::audit::now().replace(':', "")));
        std::fs::write(&path, serde_json::to_vec_pretty(&v).map_err(e)?).map_err(e)?;
        Ok(path.display().to_string())
    })
    .await
}
