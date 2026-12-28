#[path = "../src/bin/shared/mod.rs"]
mod shared;
use gtk::prelude::*;
use swytchflow::{Result, Store};
use webkit2gtk::{SnapshotOptions, SnapshotRegion, WebViewExt, glib};
fn main() -> Result<()> {
    gtk::init()?;
    let dir = std::env::temp_dir().join(format!("flow-native-{}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let file = dir.join("sample.db");
    let mut db = Store::open(&file)?;
    db.setup(
        "Northstar Studio",
        "en-IN",
        "INR",
        "Asia/Kolkata",
        540,
        1080,
    )?;
    let w = db.workspace("Northstar Studio")?;
    w.add_brand(
        "Frame & Field",
        "studio@example.org",
        "Pune, India",
        "Studio desk",
    )?;
    w.select("Frame & Field", 1)?;
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_default_size(1180, 780);
    let view = shared::webview(file)?;
    window.add(&view);
    window.show_all();
    glib::MainContext::default().block_on(async {
        for _ in 0..100 {
            glib::timeout_future(std::time::Duration::from_millis(100)).await;
            if view
                .evaluate_javascript_future("document.querySelector('h1')?.textContent", None, None)
                .await
                .is_ok_and(|v| v.to_string() == "Northstar Studio")
            {
                glib::timeout_future(std::time::Duration::from_millis(400)).await;
                let surface = view
                    .snapshot_future(SnapshotRegion::Visible, SnapshotOptions::empty())
                    .await?;
                gtk::gdk::pixbuf_get_from_surface(
                    &surface,
                    0,
                    0,
                    view.allocated_width(),
                    view.allocated_height(),
                )
                .ok_or("No pixels")?
                .savev("native.png", "png", &[])?;
                return Ok(());
            }
        }
        Err("No native workspace rendered".into())
    })
}
