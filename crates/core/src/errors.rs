//! One catalogue of the errors people meet, each with a code and the fix (B6b). The app
//! and the agent tools add the same code and fix to the message, so a person can look a
//! code up in docs/ERRORS.md, and a bug report can name it.
//!
//! Matching is on the error text, because the errors come from many places (swy, the
//! agent, the CRM). Entries are tried in order, so the more specific ones come first.

pub struct Entry {
    pub code: &'static str,
    /// Words that identify the error (lowercase); any one of them matches.
    pub matches: &'static [&'static str],
    pub title: &'static str,
    pub fix: &'static str,
}

pub const CATALOGUE: &[Entry] = &[
    // 1xx: Swytchcode and the apps behind it
    Entry { code: "E-101", matches: &["swytchcode cli not found", "cannot start swy"], title: "Swytchcode CLI missing",
        fix: "Reinstall SwytchFlow (it bundles swy), or set SWYTCHFLOW_SWY to the swy binary." },
    Entry { code: "E-102", matches: &["setup_required"], title: "App connection not set up",
        fix: "Set up the sign-in for this app in Swytchcode, then connect it again." },
    Entry { code: "E-103", matches: &["plan_limit"], title: "Swytchcode plan limit reached",
        fix: "Wait for the limit to reset or upgrade the Swytchcode plan, then try again." },
    Entry { code: "E-104", matches: &["not signed in", "http 401", "unauthorized", "timed out waiting for the swytchcode sign-in"], title: "Not signed in",
        fix: "Sign in again in Settings, under Swytchcode." },
    Entry { code: "E-105", matches: &["blocked by swytchcode policy"], title: "Blocked by a policy",
        fix: "A rule in the policy pack refused this call. Nothing was sent." },
    Entry { code: "E-107", matches: &["http 403"], title: "Access refused by the app",
        fix: "The connected account may not do this. Check its permissions, or connect it again." },
    Entry { code: "E-108", matches: &["http 429", "ratelimitexceeded"], title: "Too many requests",
        fix: "The connected app is slowing requests. Wait a minute, then try again." },
    Entry { code: "E-112", matches: &["refused the saved api key"], title: "Saved API key refused",
        fix: "Forget the key in Settings, under Swytchcode, to use your browser sign-in, or replace it with a working key." },
    Entry { code: "E-113", matches: &["no swytchcode workspace is linked", "no swytchcode workspace is chosen"], title: "No workspace chosen",
        fix: "Choose your workspace in Settings, under Swytchcode." },
    Entry { code: "E-114", matches: &["swytchcode can't be reached"], title: "Swytchcode out of reach",
        fix: "Check the internet connection of this computer, then try again." },
    Entry { code: "E-115", matches: &["swytchcode did not start the connection"], title: "Connection not started",
        fix: "Swytchcode's own answer is in the app log: Settings, This computer." },
    // 2xx: this computer
    Entry { code: "E-201", matches: &["can't be opened on this device", "could not open the crm data"], title: "CRM data can't be opened",
        fix: "The key in this computer's keychain does not fit the data. Restore the keychain or a backup. Don't delete the data folder." },
    Entry { code: "E-208", matches: &["swytchflow is busy"], title: "Busy with another task",
        fix: "Another change is running in the app. Wait for it, then try again." },
    Entry { code: "E-209", matches: &["policy pack differs", "policy validation failed"], title: "Policy pack changed",
        fix: "In Settings, under Swytchcode, use this version's pack. The old one is backed up." },
    Entry { code: "E-210", matches: &["audit log unavailable"], title: "Audit log can't be written",
        fix: "Sending is paused to keep the record whole. Check free disk space and the data folder's permissions." },
    // 3xx: drafts
    Entry { code: "E-301", matches: &["this draft changed after you opened it", "the contact changed since this was written"], title: "Draft changed",
        fix: "Open it under Approvals and read it again before you approve." },
    Entry { code: "E-302", matches: &["is not connected yet"], title: "App not connected",
        fix: "The draft stays where it is. Connect the app first, then approve it." },
    // 4xx: the agent
    Entry { code: "E-401", matches: &["agent's api key", "sign in with chatgpt or save a gemini"], title: "Agent not set up",
        fix: "In Settings, under Assistant, open Setup: sign in or add its key, then Start." },
    Entry { code: "E-402", matches: &["assistant timed out", "usage limit"], title: "Agent didn't answer",
        fix: "The model was slow or hit its usage limit. Try again later, or add a Gemini key in Settings, under Assistant." },
    // Last: the generic one, after the timeouts that have their own entry.
    Entry { code: "E-111", matches: &["timed out"], title: "Took too long",
        fix: "Check the network, then try again." },
];

/// The catalogue entry for an error text, if any.
pub fn lookup(message: &str) -> Option<&'static Entry> {
    let m = message.to_lowercase();
    CATALOGUE.iter().find(|e| e.matches.iter().any(|w| m.contains(w)))
}

/// The message with its code and fix added once. Unknown errors are returned as they are.
pub fn explain(message: &str) -> String {
    match lookup(message) {
        Some(e) if !message.contains(e.code) => format!("{message}\n{}: {}", e.code, e.fix),
        _ => message.to_string(),
    }
}

/// Just the code, for logs and diagnostics that must not carry the message itself.
pub fn code(message: &str) -> Option<&'static str> {
    lookup(message).map(|e| e.code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_documented() {
        let doc = include_str!("../../../docs/ERRORS.md");
        let mut seen = std::collections::HashSet::new();
        for e in CATALOGUE {
            assert!(seen.insert(e.code), "{} twice", e.code);
            assert!(doc.contains(&format!("| {} |", e.code)), "{} missing from docs/ERRORS.md", e.code);
            assert!(e.matches.iter().all(|w| *w == w.to_lowercase()), "{} matches must be lowercase", e.code);
        }
    }

    #[test]
    fn real_messages_get_their_code_once() {
        for (msg, want) in [
            ("A saved contact can't be opened on this device, or was changed outside the app", "E-201"),
            ("blocked by Swytchcode policy: deny by default", "E-105"),
            ("The service returned HTTP 429: rateLimitExceeded", "E-108"),
            ("This draft changed after you opened it. Read it again.", "E-301"),
            ("Gmail is not connected yet.", "E-302"),
            ("SwytchFlow is busy: setup (app, 2 min). Try again when it finishes, or stop it there.", "E-208"),
            ("setup_required", "E-102"),
            ("No Swytchcode workspace is chosen for this account.", "E-113"),
            ("Swytchcode did not start the connection.", "E-115"),
            ("assistant timed out: no reply in time", "E-402"),
            ("swy exec x: timed out", "E-111"),
        ] {
            assert_eq!(code(msg), Some(want), "{msg}");
            let once = explain(msg);
            assert!(once.ends_with(lookup(msg).unwrap().fix) && once.starts_with(msg));
            assert_eq!(explain(&once), once, "added only once");
        }
        assert_eq!(explain("something nobody planned for"), "something nobody planned for");
    }
}
