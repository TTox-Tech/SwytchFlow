//! Preferences that the app and the agent tool server both need: which agent the person
//! picked and whether they work in Agentic (chat) or Manual mode.
//!
//! One small file, `<data>/settings.json` (0600). Secrets never go here; they stay in the keychain.
//! An unreadable or unknown value falls back to the default instead of failing.

use crate::crm::Reminders;
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const FILE: &str = "settings.json";
/// Agents the app can pair with. "none" means no agent calls at all.
pub const AGENTS: [&str; 3] = ["none", "hermes", "openclaw"];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    /// Chat: the agent works with SwytchFlow's tools; everything that leaves waits for Approve.
    #[default]
    Agentic,
    /// No chat anywhere; the person uses the screens.
    Manual,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Settings {
    #[serde(default = "none")]
    pub agent: String,
    #[serde(default)]
    pub mode: Mode,
    /// False until something was saved, so the window can bring over its old local values once.
    #[serde(default)]
    pub stored: bool,
    #[serde(default)]
    pub reminders: Reminders,
}

fn none() -> String {
    "none".into()
}

impl Default for Settings {
    fn default() -> Self {
        Settings { agent: none(), mode: Mode::Agentic, stored: false, reminders: Reminders::default() }
    }
}

fn path(data: &Path) -> PathBuf {
    data.join(FILE)
}

impl Settings {
    pub fn load(data: &Path) -> Settings {
        let Ok(bytes) = std::fs::read(path(data)) else { return Settings::default() };
        let raw: serde_json::Value = serde_json::from_slice(&bytes).unwrap_or_default();
        let agent = raw["agent"].as_str().filter(|a| AGENTS.contains(a)).unwrap_or("none").to_owned();
        let mode = serde_json::from_value(raw["mode"].clone()).unwrap_or_default();
        let reminders = serde_json::from_value::<Reminders>(raw["reminders"].clone()).ok().filter(|r| r.check().is_ok()).unwrap_or_default();
        Settings { agent, mode, stored: true, reminders }
    }

    pub fn set_reminders(data: &Path, reminders: Reminders) -> Result<Settings> {
        reminders.check()?;
        let s = Settings { reminders, stored: true, ..Settings::load(data) };
        s.save(data)?;
        Ok(s)
    }

    /// Change what is given, keep the rest. Unknown values are refused, not guessed.
    pub fn update(data: &Path, agent: Option<&str>, mode: Option<&str>) -> Result<Settings> {
        let mut s = Settings::load(data);
        if let Some(a) = agent {
            if !AGENTS.contains(&a) {
                bail!("unknown agent {a:?}: use one of {}", AGENTS.join(", "));
            }
            s.agent = a.into();
        }
        if let Some(m) = mode {
            s.mode = match m {
                "agentic" => Mode::Agentic,
                "manual" => Mode::Manual,
                _ => bail!("unknown mode {m:?}: use agentic or manual"),
            };
        }
        s.stored = true;
        s.save(data)?;
        Ok(s)
    }

    fn save(&self, data: &Path) -> Result<()> {
        std::fs::create_dir_all(data)?;
        crate::files::write(&path(data), &serde_json::to_vec_pretty(self)?)
    }

    /// The chat exists only with an agent picked and Agentic mode on.
    pub fn chat_on(&self) -> bool {
        self.agent != "none" && self.mode == Mode::Agentic
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_until_saved_then_kept() {
        let dir = tempfile::tempdir().unwrap();
        let s = Settings::load(dir.path());
        assert_eq!(s, Settings::default());
        assert!(!s.stored && !s.chat_on());
        let s = Settings::update(dir.path(), Some("hermes"), None).unwrap();
        assert!(s.stored && s.chat_on());
        let s = Settings::update(dir.path(), None, Some("manual")).unwrap();
        assert_eq!((s.agent.as_str(), s.mode), ("hermes", Mode::Manual));
        assert_eq!(Settings::load(dir.path()), s);
        assert!(!s.chat_on(), "manual means no chat");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(dir.path().join(FILE)).unwrap().permissions().mode() & 0o777, 0o600);
        }
    }

    #[test]
    fn bad_values_are_refused_or_ignored() {
        let dir = tempfile::tempdir().unwrap();
        assert!(Settings::update(dir.path(), Some("gpt"), None).is_err());
        assert!(Settings::update(dir.path(), None, Some("auto")).is_err());
        assert!(!dir.path().join(FILE).exists(), "nothing saved on a refused change");
        std::fs::write(dir.path().join(FILE), r#"{"agent":"../x","mode":"turbo"}"#).unwrap();
        let s = Settings::load(dir.path());
        assert_eq!((s.agent.as_str(), s.mode), ("none", Mode::Agentic));
        std::fs::write(dir.path().join(FILE), "not json").unwrap();
        assert_eq!(Settings::load(dir.path()).agent, "none");
    }
}
