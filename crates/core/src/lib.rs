//! SwytchFlow core: a CRM that lives on this computer, with an assistant that can work in it.
//!
//! * `crm` keeps the records, their history and the drafts that wait for a person.
//! * `mcp` is the only thing the assistant can reach: a fixed set of CRM tools.
//! * `swy` is the only way out. Every call to another service goes through the Swytchcode CLI.

pub mod agent;
pub mod agent_guard;
pub mod applog;
pub mod audit;
pub mod chats;
pub mod crm;
pub mod diagnostics;
pub mod errors;
pub mod files;
#[cfg(unix)]
pub mod jail;
pub mod lease;
pub mod mcp;
pub mod readiness;
pub mod redact;
#[cfg(unix)]
pub mod sandbox;
pub mod settings;
pub mod sheet;
pub mod swy;
pub mod tls;
pub mod trace;
pub mod usage;
pub mod vault;
pub mod workspaces;

use anyhow::{anyhow, Context, Result};
use std::path::PathBuf;

/// Default policy pack installed into SwytchFlow's Swytchcode project.
pub const POLICIES: &str = include_str!("../../../policies/policies.json");

/// SHA-256 of the policy pack, as reviewed. A change to a pack must change this
/// file in the same commit, so the policy gate in CI and a reviewer both see it. The build
/// refuses (test `the_pack_matches_its_pinned_hash`) when the two disagree.
pub const PACK_PINS: &str = include_str!("../../../policies/PACK.sha256");

/// Hex SHA-256 of a policy pack's text.
pub fn pack_sha256(pack: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(pack.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod pack_tests {
    #[test]
    fn the_pack_matches_its_pinned_hash() {
        let pinned = super::PACK_PINS.split_whitespace().next();
        assert_eq!(pinned, Some(super::pack_sha256(super::POLICIES).as_str()), "update policies/PACK.sha256 (and say why in policies/CHANGES.md if it loosens a rule)");
    }
}

pub struct Ctx {
    pub data_dir: PathBuf,
    pub config_dir: PathBuf,
    pub swy: swy::Swy,
}

impl Ctx {
    fn folders() -> Result<(PathBuf, PathBuf)> {
        let dirs = directories::ProjectDirs::from("tech", "TTox", "SwytchFlow").ok_or_else(|| anyhow!("no home folder"))?;
        let data_dir = std::env::var_os("SWYTCHFLOW_HOME").map(PathBuf::from).unwrap_or_else(|| dirs.data_dir().to_path_buf());
        let config_dir = std::env::var_os("SWYTCHFLOW_HOME").map(PathBuf::from).unwrap_or_else(|| dirs.config_dir().to_path_buf());
        for d in [&data_dir, &config_dir] {
            std::fs::create_dir_all(d).with_context(|| format!("creating {}", d.display()))?;
            restrict(d);
        }
        applog::init(&data_dir);
        Ok((data_dir, config_dir))
    }

    /// Access local records even when the optional connection helper is missing.
    pub fn local_dir() -> Result<PathBuf> {
        Ok(Self::folders()?.0)
    }

    pub fn open() -> Result<Ctx> {
        let (data_dir, config_dir) = Self::folders()?;
        let token = vault::secret_get("swytchcode-token").ok().flatten();
        Ok(Ctx {
            swy: swy::Swy { bin: swy::Swy::locate()?, project: data_dir.join("swy-project"), token, audit_dir: Some(data_dir.clone()), env: vec![] },
            data_dir,
            config_dir,
        })
    }

    /// The Swytchcode workspace this device's project uses, if one is set.
    pub fn workspace(&self) -> Option<String> {
        self.swy.workspace()
    }

    /// The CRM data of this computer.
    pub fn crm(&self) -> Result<crm::Crm> {
        crm::Crm::open(&self.data_dir)
    }

    /// Back up an installed pack that differs from this build's and install this build's.
    /// Only on the person's explicit choice; run `setup` afterwards.
    pub fn replace_pack(&self) -> Result<Option<PathBuf>> {
        let _lease = lease::Lease::take_for(&self.data_dir, "replacing the policy pack")?;
        self.swy.replace_pack(POLICIES)
    }

    /// First-run setup of the private Swytchcode project + policy pack. `workspace` is the
    /// person's choice of one of their Swytchcode workspaces, `create` makes it when it is new.
    pub fn setup(&self, workspace: Option<&str>, create: bool) -> Result<()> {
        let _lease = lease::Lease::take_for(&self.data_dir, "setting up the Swytchcode project")?;
        self.swy.check_existing_pack(POLICIES)?;
        if let workspaces::Linked::Choose(all) = self.link_workspace(workspace, create)? {
            return Err(anyhow!("Your Swytchcode account has these workspaces: {}. Choose one of them.", all.join(", ")));
        }
        self.swy.ensure_project(POLICIES)?;
        self.swy.validate_policy()
    }

    /// Whose browser sign-in Swytchcode calls run under. `None` with a key: swy uses the key
    /// first, and does not say which account a key belongs to.
    pub fn active_session(&self) -> Option<String> {
        let key = self.swy.token.is_some() || std::env::var("SWYTCHCODE_TOKEN").is_ok_and(|v| !v.trim().is_empty());
        if key { None } else { self.swy.session() }
    }

    /// Keep one Swytchcode sign-in on this device and remove the other. The one to keep must
    /// be there first, so this never leaves the device without any.
    pub fn keep_sign_in(&self, keep: SignIn) -> Result<()> {
        let _lease = lease::Lease::take_for(&self.data_dir, "changing the Swytchcode sign-in")?;
        match keep {
            SignIn::Browser => {
                if self.swy.session().is_none() {
                    return Err(anyhow!("Not signed in to Swytchcode."));
                }
                vault::secret_delete("swytchcode-token")?;
            }
            SignIn::Key => {
                if self.swy.token.is_none() {
                    return Err(anyhow!("No API key is saved."));
                }
                if self.swy.session().is_some() {
                    self.swy.logout()?;
                }
            }
        }
        Ok(())
    }

    /// Sign this device out of Swytchcode: end the browser session and forget the saved key. The
    /// CRM data stays. Returns what could not be finished.
    pub fn sign_out(&self) -> Result<Vec<&'static str>> {
        let _lease = lease::Lease::take_for(&self.data_dir, "signing out of Swytchcode")?;
        let mut failed = vec![];
        if self.swy.session().is_some() && self.swy.logout().is_err() {
            failed.push("Swytchcode sign-out");
        }
        if vault::secret_delete("swytchcode-token").is_err() {
            failed.push("saved Swytchcode key");
        }
        Ok(failed)
    }
}

/// The two ways to be signed in to Swytchcode on a device.
#[derive(Clone, Copy, Debug, PartialEq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SignIn {
    Browser,
    Key,
}

/// Owner-only permissions on our folders (Unix). Windows profile folders are already per-user.
fn restrict(p: &std::path::Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o700));
    }
    let _ = p;
}

/// Open a link in the user's normal browser.
pub fn open_in_browser(url: &str) -> Result<()> {
    if !url.starts_with("https://") {
        return Err(anyhow!("refusing to open a non-https link"));
    }
    let mut opener = std::process::Command::new(if cfg!(windows) { "rundll32" } else if cfg!(target_os = "macos") { "open" } else { "xdg-open" });
    if cfg!(windows) {
        opener.arg("url.dll,FileProtocolHandler");
    }
    dispatch(opener.arg(url))
}

// An opener may echo its arguments. Never forward its output to the terminal.
fn dispatch(opener: &mut std::process::Command) -> Result<()> {
    use std::process::Stdio;
    let status = opener.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    if status.is_ok_and(|s| s.success()) {
        Ok(())
    } else {
        Err(anyhow!("Browser launch failed. Check the default browser and retry with a fresh link."))
    }
}

/// Characters that hide or reorder text a person reads: controls, bidi overrides and isolates,
/// zero-width marks and line separators. Agent-written text that a person approves must not
/// contain them, so what is shown is what is stored (Trojan Source, CVE-2021-42574).
pub fn hidden_char(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{200B}'..='\u{200F}' | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{206F}' | '\u{FEFF}' | '\u{FFF9}'..='\u{FFFB}' | '\u{E0000}'..='\u{E007F}')
}

pub fn human_bytes(b: u64) -> String {
    const U: [&str; 6] = ["B", "KB", "MB", "GB", "TB", "PB"];
    let mut v = b as f64;
    let mut i = 0;
    while v >= 1024.0 && i < U.len() - 1 {
        v /= 1024.0;
        i += 1;
    }
    if i == 0 { format!("{b} B") } else if v >= 100.0 || v.fract() < 0.05 { format!("{v:.0} {}", U[i]) } else { format!("{v:.1} {}", U[i]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[cfg(unix)]
    fn opener_requires_a_successful_exit() {
        use std::process::Command;
        assert!(dispatch(&mut Command::new("true")).is_ok());
        for program in ["false", "missing-synthetic-opener"] {
            let error = dispatch(Command::new(program).arg("private-state")).unwrap_err();
            assert!(!error.to_string().contains("private-state"));
        }
    }

    #[test]
    fn hidden_characters() {
        for c in ['\n', '\u{202E}', '\u{2066}', '\u{200B}', '\u{200D}', '\u{FEFF}', '\u{2028}', '\u{E0041}'] {
            assert!(hidden_char(c), "{c:?}");
        }
        assert!(!"Finance review, Fotos 2024 é ü 日本".chars().any(hidden_char));
    }

    #[test]
    fn bytes_are_readable() {
        assert_eq!(human_bytes(15 * (1 << 30)), "15 GB");
        assert_eq!(human_bytes(2 * (1u64 << 40)), "2 TB");
        assert_eq!(human_bytes(1536), "1.5 KB");
    }
}
