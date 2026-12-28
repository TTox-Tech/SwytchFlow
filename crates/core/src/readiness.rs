//! One answer to "what state is SwytchFlow in?", from local files only (no Swytchcode calls,
//! so it is cheap enough to ask every few seconds). The window and the
//! app's event watcher read the same thing instead of each guessing.

use crate::settings::Settings;
use serde::Serialize;
use std::path::Path;

#[derive(Debug, Serialize, PartialEq, Eq, Clone, Copy)]
#[serde(rename_all = "snake_case")]
pub enum AgentState {
    /// No agent picked, or Manual mode.
    Off,
    /// Picked, but nothing answers on its local port.
    Stopped,
    Running,
}

#[derive(Debug, Serialize)]
pub struct Readiness {
    pub settings: Settings,
    pub agent: AgentState,
    /// None when the CRM data can't be opened: then `trouble` says why.
    pub crm: Option<crate::crm::Summary>,
    pub trouble: Option<String>,
    /// Who holds the writer lease, when someone does.
    pub busy: Option<String>,
    /// Billed Swytchcode calls from this device this month (F-134).
    pub swytchcode_calls: crate::usage::Usage,
}

pub fn agent_state(s: &Settings) -> AgentState {
    if !s.chat_on() {
        return AgentState::Off;
    }
    match crate::agent::Agent::parse(&s.agent) {
        Ok(a) if a.port_open() => AgentState::Running,
        _ => AgentState::Stopped,
    }
}

pub fn check(data: &Path) -> Readiness {
    let settings = Settings::load(data);
    let (crm, trouble) = match crate::crm::Crm::open(data).and_then(|c| c.summary()) {
        Ok(s) => (Some(s), None),
        Err(e) => (None, Some(format!("{e:#}"))),
    };
    Readiness {
        agent: agent_state(&settings),
        settings,
        crm,
        trouble,
        busy: crate::lease::holder(data),
        swytchcode_calls: crate::usage::this_month(data),
    }
}

/// Changes whenever a file the window shows changes: the CRM (the assistant works in it too) or
/// the settings. Only file sizes and times are read, so it is cheap to check twice a second.
pub fn signature(data: &Path) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    let mut stamp = |p: &Path| {
        p.file_name().hash(&mut h);
        if let Ok(m) = std::fs::metadata(p) {
            m.len().hash(&mut h);
            m.modified().ok().hash(&mut h);
        }
    };
    for f in [crate::crm::FILE, crate::settings::FILE] {
        stamp(&data.join(f));
    }
    h.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_folder_is_off_with_nothing_waiting() {
        let _key = crate::vault::test_key();
        let dir = tempfile::tempdir().unwrap();
        let r = check(dir.path());
        assert_eq!(r.agent, AgentState::Off);
        assert!(r.trouble.is_none() && r.busy.is_none(), "{:?}", r.trouble);
        assert_eq!(r.crm.as_ref().map(|c| (c.contacts, c.waiting_drafts)), Some((0, 0)));
        assert_eq!(serde_json::to_value(&r).unwrap()["settings"]["mode"], "agentic");
    }

    #[test]
    fn the_signature_moves_when_a_watched_file_changes() {
        let dir = tempfile::tempdir().unwrap();
        let empty = signature(dir.path());
        assert_eq!(empty, signature(dir.path()), "stable while nothing changes");
        std::fs::write(dir.path().join(crate::crm::FILE), "x").unwrap();
        let crm = signature(dir.path());
        assert_ne!(empty, crm);
        std::fs::write(dir.path().join("unrelated.log"), "x").unwrap();
        assert_eq!(crm, signature(dir.path()), "other files are ignored");
        std::fs::write(dir.path().join(crate::settings::FILE), "{}").unwrap();
        assert_ne!(crm, signature(dir.path()));
    }

    #[test]
    fn a_picked_agent_with_no_server_is_stopped_and_manual_is_off() {
        let dir = tempfile::tempdir().unwrap();
        // Nothing listens on OpenClaw's port in tests.
        let s = Settings::update(dir.path(), Some("openclaw"), None).unwrap();
        if crate::agent::Agent::OpenClaw.port_open() {
            return;
        }
        assert_eq!(agent_state(&s), AgentState::Stopped);
        let s = Settings::update(dir.path(), None, Some("manual")).unwrap();
        assert_eq!(agent_state(&s), AgentState::Off);
    }
}
