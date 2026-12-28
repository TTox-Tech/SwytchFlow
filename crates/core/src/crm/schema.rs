//! The tables, and how one version of them becomes the next.

/// What a column holds, and what it holds when nobody filled it in.
#[derive(Clone, Copy, PartialEq)]
pub enum Col {
    Text,
    /// Text or a link to another record; may be empty (NULL).
    Maybe,
    Int,
    Flag,
    List,
    Map,
    /// Any other JSON.
    Json,
}
use Col::*;

/// What happens to a record when the one it points at is removed.
#[derive(Clone, Copy, PartialEq)]
pub enum Gone {
    Take,
    Clear,
}

/// One kind of record. Its columns are the fields of its struct, so the store can read, write
/// and take back every kind the same way.
pub struct Table {
    pub kind: &'static str,
    pub name: &'static str,
    pub cols: &'static [(&'static str, Col)],
    /// Column, the kind it points at, and what to do when that one goes.
    pub refs: &'static [(&'static str, &'static str, Gone)],
}

/// In the order they depend on each other: a record only points at kinds above it.
pub const TABLES: &[Table] = &[
    Table { kind: "business", name: "business", cols: &[("id", Text), ("name", Text), ("template", Text), ("currency", Text)], refs: &[] },
    Table { kind: "pipeline", name: "pipelines", cols: &[("id", Text), ("name", Text), ("position", Int)], refs: &[] },
    Table { kind: "stage", name: "stages", cols: &[("id", Text), ("pipeline", Text), ("name", Text), ("outcome", Text), ("position", Int), ("chance", Int), ("stale_days", Int)], refs: &[("pipeline", "pipeline", Gone::Take)] },
    Table { kind: "field", name: "fields", cols: &[("id", Text), ("on", Text), ("name", Text), ("kind", Text), ("options", List), ("position", Int), ("removed", Flag)], refs: &[] },
    Table { kind: "company", name: "companies", cols: &[("id", Text), ("name", Text), ("domain", Text), ("address", Text), ("phone", Text), ("country", Text), ("tax_id", Text), ("created", Text)], refs: &[] },
    Table {
        kind: "contact",
        name: "contacts",
        cols: &[("id", Text), ("name", Text), ("email", Text), ("more_emails", List), ("phone", Text), ("more_phones", List), ("company_id", Maybe), ("role", Text), ("legal", Text), ("source", Text), ("tags", List), ("do_not_contact", Flag), ("consent", Map), ("fields", Map), ("created", Text), ("updated", Text)],
        refs: &[("company_id", "company", Gone::Clear)],
    },
    Table {
        kind: "deal",
        name: "deals",
        cols: &[("id", Text), ("title", Text), ("contact_id", Text), ("stage", Text), ("amount", Int), ("currency", Text), ("fields", Map), ("created", Text), ("updated", Text), ("stage_since", Text), ("closes", Text), ("lost_reason", Text)],
        refs: &[("contact_id", "contact", Gone::Take)],
    },
    Table { kind: "deal_person", name: "deal_people", cols: &[("id", Text), ("deal_id", Text), ("contact_id", Text), ("role", Text)], refs: &[("deal_id", "deal", Gone::Take), ("contact_id", "contact", Gone::Take)] },
    Table { kind: "view", name: "views", cols: &[("id", Text), ("on", Text), ("name", Text), ("look", Json), ("pinned", Flag), ("created", Text)], refs: &[] },
    Table { kind: "task", name: "tasks", cols: &[("id", Text), ("title", Text), ("due", Text), ("time", Text), ("kind", Text), ("important", Flag), ("note", Text), ("repeats", Text), ("first", Text), ("done", Flag), ("contact_id", Maybe), ("deal_id", Maybe), ("created", Text)], refs: &[("contact_id", "contact", Gone::Take), ("deal_id", "deal", Gone::Clear)] },
    Table { kind: "note", name: "notes", cols: &[("id", Text), ("text", Text), ("contact_id", Text), ("deal_id", Maybe), ("created", Text)], refs: &[("contact_id", "contact", Gone::Take), ("deal_id", "deal", Gone::Clear)] },
    Table {
        kind: "activity",
        name: "activities",
        cols: &[("id", Text), ("kind", Text), ("title", Text), ("text", Text), ("at", Text), ("minutes", Int), ("contact_id", Text), ("deal_id", Maybe), ("created", Text)],
        refs: &[("contact_id", "contact", Gone::Take), ("deal_id", "deal", Gone::Clear)],
    },
    Table {
        kind: "draft",
        name: "drafts",
        cols: &[("id", Text), ("contact_id", Text), ("deal_id", Maybe), ("action", Json), ("by", Text), ("state", Text), ("hash", Text), ("note", Text), ("created", Text), ("updated", Text)],
        refs: &[("contact_id", "contact", Gone::Take), ("deal_id", "deal", Gone::Clear)],
    },
];

pub fn table(kind: &str) -> Option<&'static Table> {
    TABLES.iter().find(|t| t.kind == kind)
}

pub fn rank(kind: &str) -> usize {
    TABLES.iter().position(|t| t.kind == kind).unwrap_or(TABLES.len())
}

/// Version 1 was the older file, where each row was encrypted by itself (`old`).
pub const FIRST: i64 = 2;

/// Each step takes the tables one version further. Once a step is released it never changes:
/// a new version is a new step.
pub const STEPS: &[&str] = &[include_str!("schema_2.sql"), include_str!("schema_3.sql"), include_str!("schema_4.sql"), include_str!("schema_5.sql")];
