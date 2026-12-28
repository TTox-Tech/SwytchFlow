//! Which part of the CRM may use which. Links go one way only, so a part can be changed or taken
//! out without reading the others.

const MAY_USE: &[(&str, &str, &[&str])] = &[
    ("kernel", include_str!("kernel.rs"), &[]),
    ("schema", include_str!("schema.rs"), &[]),
    ("file", include_str!("file.rs"), &["kernel", "schema", "old"]),
    ("filter", include_str!("filter.rs"), &["kernel", "fields"]),
    ("store", include_str!("store.rs"), &["kernel", "schema", "file", "fields", "filter"]),
    ("fields", include_str!("fields.rs"), &["kernel", "store"]),
    ("records", include_str!("records.rs"), &["kernel", "store", "fields", "filter"]),
    ("saved", include_str!("saved.rs"), &["kernel", "store", "fields", "filter", "records", "sales"]),
    ("setup", include_str!("setup.rs"), &["kernel", "store", "fields"]),
    ("sales", include_str!("sales.rs"), &["kernel", "store", "fields", "filter", "setup", "records"]),
    ("work", include_str!("work.rs"), &["kernel", "store", "records", "sales"]),
    ("outbox", include_str!("outbox.rs"), &["kernel", "store", "records"]),
    ("agenda", include_str!("agenda.rs"), &["kernel", "store", "work", "outbox"]),
    ("tidy", include_str!("tidy.rs"), &["kernel", "store", "fields", "records", "sales", "outbox"]),
    ("timeline", include_str!("timeline.rs"), &["kernel", "store", "records", "outbox"]),
    ("backup", include_str!("backup.rs"), &["file", "schema", "store"]),
    ("views", include_str!("views.rs"), &["kernel", "store", "fields", "setup", "records", "sales", "work", "outbox"]),
    ("import", include_str!("import.rs"), &["kernel", "store", "fields", "setup", "records", "sales"]),
    ("export", include_str!("export.rs"), &["kernel", "store", "schema", "fields", "setup", "records", "sales"]),
    ("samples", include_str!("samples.rs"), &["kernel", "store", "setup", "records", "sales", "work", "outbox"]),
    // Reads the first form of the file once. It may know everything; only `file` calls it.
    ("old", include_str!("old.rs"), &["file", "schema", "setup", "store"]),
];

/// Every `super::name` in the source. The parts name each other in no other way.
fn used(source: &str) -> Vec<&str> {
    source.lines().filter(|l| !l.trim_start().starts_with("//")).flat_map(|l| l.split("super::").skip(1)).map(|r| r.split(|c: char| !c.is_ascii_lowercase()).next().unwrap_or("")).collect()
}

#[test]
fn a_part_uses_only_the_parts_it_may() {
    for (part, source, may) in MAY_USE {
        // `store` names itself once, in the macro that marks a struct as a record.
        assert!(source.matches("crate::crm").count() <= usize::from(*part == "store"), "{part}: write super::, not crate::crm::");
        for u in used(source) {
            // An empty name is `super::*`, which would hide what is used.
            assert!(may.contains(&u), "{part} uses {u:?}. Allowed: {may:?}");
        }
    }
}

#[test]
fn every_part_is_listed() {
    let listed: Vec<&str> = MAY_USE.iter().map(|m| m.0).chain(["layers", "tests"]).collect();
    for m in include_str!("mod.rs").lines().filter_map(|l| l.strip_prefix("mod ")?.strip_suffix(';')) {
        assert!(listed.contains(&m), "add {m} to MAY_USE");
    }
}
