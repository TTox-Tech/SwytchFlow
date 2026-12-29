// New versions of the app: found and installed only when the person asks.
//
// The download must carry a signature made with the maintainer's key, for exactly the version that
// was announced (`requireSignedVersion` in tauri.conf.json). A build without the public key, and an
// app that is not an installed package (a container, a development build), offers no updates.
use super::*;
use tauri_plugin_updater::{Update, UpdaterExt};

#[derive(Default)]
pub(crate) struct Found(Mutex<Option<Update>>);

#[derive(Serialize)]
pub(crate) struct NewVersion {
    version: String,
    /// The release's own list of changes, one line each.
    notes: Vec<String>,
}

/// Whether this copy of the app can update itself.
pub(crate) fn offered(app: &tauri::AppHandle) -> bool {
    has_key(&app.config().plugins.0) && tauri::utils::platform::bundle_type().is_some()
}

fn has_key(plugins: &HashMap<String, serde_json::Value>) -> bool {
    plugins.get("updater").and_then(|u| u["pubkey"].as_str()).is_some_and(|k| !k.trim().is_empty())
}

/// The bullet points of the release notes, as plain text.
fn changes(notes: &str) -> Vec<String> {
    notes.lines()
        .filter_map(|l| l.trim().strip_prefix("- ").or_else(|| l.trim().strip_prefix("* ")))
        .map(|l| l.chars().filter(|c| !swytchflow_core::hidden_char(*c)).take(200).collect::<String>())
        .filter(|l| !l.trim().is_empty())
        .take(8)
        .collect()
}

#[tauri::command]
pub(crate) async fn updates_offered(app: tauri::AppHandle) -> R<bool> {
    blocking(move || Ok(offered(&app))).await
}

/// Ask GitHub for the newest published release. None when this is the newest.
#[tauri::command]
pub(crate) async fn update_check(app: tauri::AppHandle) -> R<Option<NewVersion>> {
    blocking(move || {
        if !offered(&app) {
            return Err("This copy of the app can't update itself.".into());
        }
        swytchflow_core::tls::use_everywhere();
        let updater = app.updater_builder().timeout(std::time::Duration::from_secs(30)).build().map_err(e)?;
        let found = tauri::async_runtime::block_on(updater.check()).map_err(e)?;
        let view = found.as_ref().map(|u| NewVersion { version: u.version.clone(), notes: changes(u.body.as_deref().unwrap_or_default()) });
        *app.state::<Found>().0.lock().unwrap() = found;
        Ok(view)
    })
    .await
}

/// Download, check and install what `update_check` found, then restart.
#[tauri::command]
pub(crate) async fn update_install(app: tauri::AppHandle) -> R<()> {
    blocking(move || {
        let update = app.state::<Found>().0.lock().unwrap().clone().ok_or("Check for updates again.")?;
        // The signature is checked by the download, before anything is replaced.
        let bytes = tauri::async_runtime::block_on(update.download(|_, _| {}, || {})).map_err(e)?;
        // On Windows the installer closes the app itself.
        update.install(bytes).map_err(e)?;
        app.restart()
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_without_a_key_offers_no_updates_and_the_key_config_is_strict() {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let updater = &conf["plugins"]["updater"];
        assert_eq!(updater["requireSignedVersion"], true, "an old release must not pass as a new one");
        assert!(updater["endpoints"].as_array().unwrap().iter().all(|u| u.as_str().unwrap().starts_with("https://github.com/TTox-Tech/SwytchFlow/")));
        for unsafe_key in ["dangerousInsecureTransportProtocol", "dangerousAcceptInvalidCerts", "dangerousAcceptInvalidHostnames", "allowDowngrades"] {
            assert!(updater.get(unsafe_key).is_none(), "{unsafe_key}");
        }
        let with = |key: &str| HashMap::from([("updater".to_string(), serde_json::json!({ "pubkey": key }))]);
        assert!(!has_key(&HashMap::new()) && !has_key(&with(" ")) && has_key(&with("abc")));
    }

    #[test]
    fn only_the_list_of_changes_is_shown_from_the_notes() {
        let notes = "# v0.2.0\nCheck a download:\n- Faster scans\n* Paste works\u{202e}\n- \n    sha256sum\n";
        assert_eq!(changes(notes), ["Faster scans", "Paste works"]);
        assert_eq!(changes(&"- x\n".repeat(50)).len(), 8);
    }

    /// The updater itself, with this app's settings, a test key and a server on this machine: only
    /// a file signed for the announced version replaces the app.
    #[cfg(target_os = "linux")]
    #[test]
    fn only_a_file_signed_for_the_announced_version_is_installed() {
        use std::io::{Read, Write};
        const APP: &[u8] = include_bytes!("../testdata/update.AppImage");
        const SIGNATURE: &str = include_str!("../testdata/update.AppImage.sig");
        const KEY: &str = include_str!("../testdata/update.pub");
        crate::tests::commands();
        swytchflow_core::tls::use_everywhere();
        let dir = std::env::temp_dir().join(format!("sd-updater-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // Some(error or not) for one announced version and one downloaded file; None: no update.
        let attempt = |version: &str, file: Vec<u8>| -> Option<(bool, Vec<u8>)> {
            let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            let at = format!("http://{}", server.local_addr().unwrap());
            let platform = format!("linux-{}", std::env::consts::ARCH);
            let latest = serde_json::json!({ "version": version, "notes": "- x", "platforms": { platform: { "signature": SIGNATURE.trim(), "url": format!("{at}/app") } } }).to_string();
            std::thread::spawn(move || {
                for stream in server.incoming() {
                    let mut stream = stream.unwrap();
                    let mut head = [0; 2048];
                    let n = stream.read(&mut head).unwrap();
                    let body = if head[..n].starts_with(b"GET /app") { file.clone() } else { latest.clone().into_bytes() };
                    let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                    let _ = stream.write_all(&body);
                }
            });
            let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
            let mut updater = conf["plugins"]["updater"].clone();
            updater["pubkey"] = KEY.trim().into();
            updater["endpoints"] = serde_json::json!([format!("{at}/latest.json")]);
            updater["dangerousInsecureTransportProtocol"] = true.into();
            let mut context = tauri::test::mock_context(tauri::test::noop_assets());
            context.config_mut().version = Some("0.1.0".into());
            context.config_mut().plugins.0.insert("updater".into(), updater);
            let app = tauri::test::mock_builder().plugin(tauri_plugin_updater::Builder::new().build()).build(context).unwrap();
            let installed = dir.join("app.AppImage");
            std::fs::write(&installed, b"\x7fELF the installed app").unwrap();
            let updater = app.updater_builder().executable_path(&installed).no_proxy().build().unwrap();
            let update = tauri::async_runtime::block_on(updater.check()).unwrap()?;
            let done = tauri::async_runtime::block_on(update.download_and_install(|_, _| {}, || {}));
            Some((done.is_ok(), std::fs::read(&installed).unwrap()))
        };
        let old = b"\x7fELF the installed app".to_vec();
        assert_eq!(attempt("0.2.0", APP.to_vec()), Some((true, APP.to_vec())));
        assert_eq!(attempt("0.3.0", APP.to_vec()), Some((false, old.clone())), "an older release announced as a newer one");
        assert_eq!(attempt("0.2.0", [APP, b"x"].concat()), Some((false, old)), "a changed file");
        assert_eq!(attempt("0.1.0", APP.to_vec()), None, "not newer");
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
