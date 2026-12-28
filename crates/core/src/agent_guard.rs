//! What one message from the person lets the agent do: 40 tool calls, of which at most 8 may change
//! something. A loop or a prompt injection stops there and the agent has to report back.

use anyhow::{bail, Result};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Per message from the person.
pub const TURN_CALLS: u32 = 40;
pub const TURN_WRITES: u32 = 8;
/// Without a new message (a gateway started outside the app), the budget refills after this.
const TURN_WINDOW: Duration = Duration::from_secs(15 * 60);

/// Tools that change something on this device.
const WRITES: &[&str] = &["add_contact", "update_contact", "add_deal", "update_deal", "add_task", "change_task", "finish_task", "add_note", "draft_email", "draft_meeting", "withdraw_draft"];

struct Budget {
    since: Instant,
    calls: u32,
    writes: u32,
}

static BUDGET: Mutex<Option<Budget>> = Mutex::new(None);

/// The person sent a message: the agent gets a fresh budget.
pub fn new_turn() {
    *BUDGET.lock().unwrap_or_else(|p| p.into_inner()) = Some(Budget { since: Instant::now(), calls: 0, writes: 0 });
}

/// Count one tool call, or refuse it when this turn's budget is spent. A write counts against
/// the smaller budget only once it succeeds (`wrote`): a refused write changed nothing.
pub fn take(tool: &str) -> Result<()> {
    let mut slot = BUDGET.lock().unwrap_or_else(|p| p.into_inner());
    let b = slot.get_or_insert_with(|| Budget { since: Instant::now(), calls: 0, writes: 0 });
    if b.since.elapsed() > TURN_WINDOW {
        *b = Budget { since: Instant::now(), calls: 0, writes: 0 };
    }
    let write = WRITES.contains(&tool);
    if b.calls >= TURN_CALLS || (write && b.writes >= TURN_WRITES) {
        bail!(
            "Tool budget for this message is used up ({} calls, {} that change something). Stop here, tell the person what you found and what you would do next, and wait for their reply.",
            TURN_CALLS,
            TURN_WRITES
        );
    }
    b.calls += 1;
    Ok(())
}

/// A tool call succeeded; if it was a write, it uses up one of this turn's writes.
pub fn wrote(tool: &str) {
    if WRITES.contains(&tool) {
        if let Some(b) = BUDGET.lock().unwrap_or_else(|p| p.into_inner()).as_mut() {
            b.writes += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_has_a_call_budget_and_a_smaller_write_budget() {
        new_turn();
        take("add_note").unwrap();
        for _ in 0..TURN_WRITES {
            take("add_task").unwrap();
            wrote("add_task");
        }
        assert!(take("draft_email").is_err(), "writes stop first");
        take("crm_overview").unwrap();
        for _ in 0..(TURN_CALLS - TURN_WRITES - 2) {
            take("search_crm").unwrap();
        }
        let err = take("crm_overview").unwrap_err().to_string();
        assert!(err.contains("tell the person"), "{err}");
        new_turn();
        take("draft_email").unwrap();
    }

    #[test]
    fn every_tool_that_changes_something_counts_as_a_write() {
        for t in crate::mcp::tools().as_array().unwrap() {
            let read_only = t["description"].as_str().unwrap().contains("Read-only");
            assert_eq!(!read_only, WRITES.contains(&t["name"].as_str().unwrap()), "{}", t["name"]);
        }
    }
}
