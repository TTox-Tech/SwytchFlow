mod shared;
use gtk::prelude::*;
use swytchflow::Result;
use webkit2gtk::glib;
fn main() -> Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    let dir = glib::user_data_dir().join("swytchflow");
    std::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)?;
    let path = dir.join("workspace.db");
    gtk::init()?;
    let window = gtk::Window::new(gtk::WindowType::Toplevel);
    window.set_title("SwytchFlow");
    window.set_default_size(1180, 780);
    let view = shared::webview(path)?;
    window.add(&view);
    window.connect_destroy(|_| gtk::main_quit());
    window.show_all();
    gtk::main();
    Ok(())
}
