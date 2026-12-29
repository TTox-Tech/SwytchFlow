//! A support bundle someone can send without leaking anything (F-109): versions, platform,
//! readiness and the audit chain's state. No contacts, addresses, amounts, tokens or paths under the
//! home folder.

use serde_json::{json, Value};
use std::path::Path;

/// `swy --version`, or None when it is missing or does not answer within 20 s.
pub fn swy_version() -> Option<String> {
    let path = crate::swy::Swy::locate().ok()?;
    let mut cmd = std::process::Command::new(path);
    cmd.arg("--version");
    let out = crate::swy::output_within(cmd, std::time::Duration::from_secs(20), None).ok().filter(|o| o.status.success())?;
    Some(String::from_utf8_lossy(&out.stdout).trim().chars().take(80).collect())
}

pub fn collect(data: &Path, swy_version: Option<&str>) -> Value {
    let r = crate::readiness::check(data);
    let audit = crate::audit::verify(data).map_err(|e| e.to_string());
    json!({
        "format": "swytchflow-diagnostics/1",
        "generated_at": crate::audit::now(),
        "app_version": env!("CARGO_PKG_VERSION"),
        "platform": { "os": std::env::consts::OS, "arch": std::env::consts::ARCH,
                      "cpus": std::thread::available_parallelism().map_or(0, |n| n.get()) },
        "swytchcode_cli": swy_version,
        "policy_pack_sha256": crate::pack_sha256(crate::POLICIES),
        "settings": { "agent": r.settings.agent, "mode": r.settings.mode },
        "agent": r.agent,
        // Counts only: how much business someone does is nobody's concern.
        "crm": r.crm.as_ref().map(|c| json!({ "contacts": c.contacts, "open_deals": c.open_deals, "won_deals": c.won_deals, "open_tasks": c.open_tasks, "waiting_drafts": c.waiting_drafts })),
        "crm_opens": r.trouble.is_none(),
        "busy": r.busy.is_some(),
        "swytchcode_calls_this_month": r.swytchcode_calls,
        // Already redacted when written (BE-12), and read back through the same filter.
        "app_log_tail": crate::applog::tail(data, 200),
        "audit_log": match audit {
            Ok(i) => json!({ "lines": i.lines, "intact": i.intact(), "breaks": i.breaks.len(), "cut": i.cut, "before_chain": i.before_chain, "unreadable": i.unreadable }),
            Err(_) => json!({ "readable": false }),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_carry_no_personal_data() {
        let _key = crate::vault::test_key();
        let dir = tempfile::tempdir().unwrap();
        crate::settings::Settings::update(dir.path(), Some("hermes"), None).unwrap();
        let mut crm = crate::crm::Crm::open(dir.path()).unwrap();
        crm.add_contact(crate::crm::By::Person, &crate::crm::ContactInput { name: Some("Asha Rao".into()), email: Some("asha@rao.example".into()), ..Default::default() }).unwrap();
        let v = collect(dir.path(), Some("swytchcode 2.28.5"));
        assert_eq!(v["settings"]["agent"], "hermes");
        assert_eq!(v["crm"]["contacts"], 1);
        assert_eq!(v["audit_log"]["lines"], 0);
        let text = v.to_string();
        let home = dir.path().display().to_string();
        assert!(!text.contains(&home) && !text.contains('@') && !text.contains("Asha"), "{text}");
    }
}
