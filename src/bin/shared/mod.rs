use base64::{Engine, engine::general_purpose::STANDARD};
use gtk::prelude::*;
use swytchflow::{Result, Store};
use webkit2gtk::{UserContentManager, UserContentManagerExt, WebView, WebViewExt, gio, glib};
fn html() -> String {
    include_str!("../../../ui/index.html")
        .replace("/*STYLE*/", include_str!("../../../ui/style.css"))
        .replace("/*APP*/", include_str!("../../../ui/app.js"))
        .replace(
            "FONT_BODY",
            &STANDARD.encode(include_bytes!(
                "../../../ui/fonts/HankenGrotesk-latin.woff2"
            )),
        )
        .replace(
            "FONT_MONO",
            &STANDARD.encode(include_bytes!(
                "../../../ui/fonts/IBMPlexMono-400-latin.woff2"
            )),
        )
}
pub fn webview(path: std::path::PathBuf) -> Result<WebView> {
    let manager = UserContentManager::new();
    let view = WebView::with_user_content_manager(&manager);
    let weak = view.downgrade();
    manager.connect_script_message_received(Some("workspace"), move |_, message| {
        let Some(view) = weak.upgrade() else { return };
        let Some(value) = message.js_value() else {
            return;
        };
        let input = value.to_string();
        let file = path.clone();
        glib::MainContext::default().spawn_local(async move {
            let output = gio::spawn_blocking(move || {
                Store::open(file).and_then(|mut db| db.desktop(&input)).ok()
            })
            .await
            .ok()
            .flatten();
            let data = serde_json::to_string(&output).unwrap_or_default();
            view.evaluate_javascript(
                &format!("receive({data})"),
                None,
                None,
                None::<&gio::Cancellable>,
                |_| {},
            );
        });
    });
    if !manager.register_script_message_handler("workspace") {
        return Err("Cannot initialize local workspace".into());
    }
    view.load_html(&html(), None);
    Ok(view)
}
