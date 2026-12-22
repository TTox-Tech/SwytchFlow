use std::process::Command;
#[test]
fn restart() {
    let dir = std::env::temp_dir().join(format!(
        "flow-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let run = |args: &str, ok: bool| {
        let out = Command::new(env!("CARGO_BIN_EXE_swytchflow"))
            .current_dir(&dir)
            .arg("local.db")
            .args(args.split_whitespace())
            .output()
            .unwrap();
        assert_eq!(out.status.success(), ok, "{out:?}");
        String::from_utf8(out.stdout).unwrap()
    };
    for n in ["A", "B"] {
        assert!(
            run(&format!("{n} setup hi-IN INR Asia/Kolkata 540 1080"), true).contains("Draft only")
        );
    }
    run("A brand East e@example.org Office one", true);
    run("A brand West w@example.org Studio two", true);
    run("B select East 1", false);
    assert!(run("B show", true).contains("revision 1 · Draft only"));
    run("A select West 1", true);
    assert!(run("A preview editor", true).contains("Sample Studio"));
    assert_eq!(
        run("A show", true).trim(),
        "hi-IN INR Asia/Kolkata 09:00-18:00 · revision 2 · West · live contacts 0"
    );
    std::fs::remove_file(dir.join("local.db")).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
fn reopen_last_workspace_and_review() -> swytchflow::Result<()> {
    use swytchflow::Store;
    let dir = std::env::temp_dir().join(format!(
        "flow-review-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    std::fs::create_dir(&dir)?;
    let file = dir.join("demo.db");
    {
        let mut db = Store::open(&file)?;
        for name in ["A", "Z"] {
            db.setup(name, "hi-IN", "INR", "UTC", 60, 120)?;
        }
        let w = db.workspace("Z")?;
        w.add_brand("Film", "film@example.org", "Demo", "Desk")?;
        w.select("Film", 1)?;
        let snapshot =
            db.desktop(r#"{"workspace":"Z","op":"layout","fields":["Name","Phone"],"rev":2}"#)?;
        db.desktop(&serde_json::json!({"workspace":"Z","op":"decide","approve":true,"digest":snapshot["digest"]}).to_string())?;
    }
    {
        let mut db = Store::open(&file)?;
        assert_eq!(db.desktop(r#"{"op":"list"}"#)?["names"][0], "Z");
        let state = db.desktop(r#"{"workspace":"Z","op":"open"}"#)?;
        assert_eq!(state["decision"], true);
        assert_eq!(state["plan"]["fields"][1], "Phone");
        assert!(db.desktop(r#"{"workspace":"A","op":"open"}"#)?["decision"].is_null());
    }
    std::fs::remove_file(file)?;
    std::fs::remove_dir(dir)?;
    Ok(())
}
