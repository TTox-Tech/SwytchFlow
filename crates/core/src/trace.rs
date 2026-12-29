//! What the agent did while it answered: its thinking and each tool step, in order (F-188).
//!
//! The gateway names a step only when it starts and reports every step as completed, even one the
//! app refused. The app serves the tools, so it knows both: `title` names a step, `outcome` says
//! what came back in counts. No names, addresses or ids: the trace is saved with the chat.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::Instant;

/// Thinking kept per reply. Longer thinking is cut here, not while it streams.
const MAX_THINKING: usize = 40_000;
const MAX_STEPS: usize = 200;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Default)]
pub struct Step {
    /// "thinking" or "tool".
    pub kind: String,
    /// The thinking itself, or the step's name.
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// What the tool answered, in a few words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// "running", "completed" or "failed". Thinking has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub status: String,
    #[serde(default)]
    pub ms: u64,
}

/// One reply's trace while it is being made.
#[derive(Default)]
pub struct Trace {
    steps: Vec<Step>,
    /// The gateway's call id and start of each entry, same order as `steps`.
    calls: Vec<(String, Option<Instant>)>,
    thought: usize,
}

impl Trace {
    pub fn think(&mut self, text: &str) {
        let room = MAX_THINKING.saturating_sub(self.thought);
        let part: String = text.chars().take(room).collect();
        if part.is_empty() {
            return;
        }
        self.thought += part.chars().count();
        let full = self.steps.len() >= MAX_STEPS;
        match self.steps.last_mut() {
            Some(s) if s.kind == "thinking" => s.text.push_str(&part),
            _ if !full => {
                self.steps.push(Step { kind: "thinking".into(), text: part, ..Step::default() });
                self.calls.push((String::new(), None));
            }
            _ => {}
        }
    }

    /// A step started or ended. Returns it as it stands now.
    pub fn tool(&mut self, id: &str, tool: &str, label: &str, status: &str) -> Option<Step> {
        let id = if id.is_empty() { tool } else { id };
        let at = match self.calls.iter().rposition(|(c, _)| c == id) {
            Some(at) => at,
            None if self.steps.len() < MAX_STEPS => {
                let text = title(tool).map(str::to_owned).unwrap_or_else(|| if label.is_empty() { tool.into() } else { label.into() });
                self.steps.push(Step { kind: "tool".into(), text, tool: Some(tool.into()), status: "running".into(), ..Step::default() });
                self.calls.push((id.into(), Some(Instant::now())));
                self.steps.len() - 1
            }
            None => return None,
        };
        let s = &mut self.steps[at];
        if status != "running" {
            // A step the app refused stays failed: the gateway calls it completed.
            if s.status != "failed" {
                s.status = if status == "failed" { "failed" } else { "completed" }.into();
            }
            s.ms = self.calls[at].1.map_or(0, |t| t.elapsed().as_millis() as u64);
        }
        Some(s.clone())
    }

    /// The app's own answer to a tool call. It arrives before the gateway reports the step's end,
    /// without the gateway's id: it belongs to the oldest running step of that name without one.
    pub fn answered(&mut self, name: &str, answer: Result<&Value, &str>) -> Option<(String, Step)> {
        let at = self.steps.iter().position(|s| s.status == "running" && s.outcome.is_none() && s.tool.as_deref().is_some_and(|t| short(t) == name))?;
        let s = &mut self.steps[at];
        match answer {
            Ok(v) => s.outcome = outcome(name, v),
            Err(why) => {
                s.status = "failed".into();
                s.outcome = Some(why.chars().take(300).collect());
            }
        }
        Some((self.calls[at].0.clone(), s.clone()))
    }

    /// The finished trace. Key-shaped text is taken out: a model can repeat what it was told.
    pub fn done(self) -> Vec<Step> {
        self.steps.into_iter().map(|mut s| {
            if s.kind == "thinking" {
                s.text = crate::redact::redact(s.text.trim()).0;
            } else if s.status == "running" {
                s.status = "failed".into();
            }
            s
        }).filter(|s| !s.text.is_empty()).collect()
    }
}

/// The tool's own name: gateways put the server's name in front (`mcp_swytchflow_add_task`).
fn short(tool: &str) -> &str {
    tool.rsplit_once("swytchflow_").map_or(tool, |(_, name)| name)
}

/// A step in plain words. None for a tool SwytchFlow doesn't serve.
pub fn title(tool: &str) -> Option<&'static str> {
    Some(match short(tool) {
        "crm_overview" => "Look at the CRM",
        "search_crm" => "Search the CRM",
        "get_contact" => "Open a contact",
        "list_deals" => "Look at the deals",
        "add_contact" => "Add a contact",
        "update_contact" => "Change a contact",
        "add_deal" => "Add a deal",
        "update_deal" => "Change a deal",
        "add_task" => "Add a task",
        "change_task" => "Change a task",
        "finish_task" => "Finish a task",
        "add_note" => "Write a note",
        "draft_email" => "Write an email draft",
        "draft_meeting" => "Write an invitation draft",
        "list_drafts" => "Look at the drafts",
        "withdraw_draft" => "Take back a draft",
        _ => return None,
    })
}

fn count(n: u64, one: &str) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    format!("{out} {one}{}", if n == 1 { "" } else { "s" })
}

/// What came back, in counts. None when the step's name already says it all.
fn outcome(name: &str, v: &Value) -> Option<String> {
    let len = |k: &str| v[k].as_array().map(|a| a.len() as u64);
    match name {
        "crm_overview" => Some(format!("{}, {}", count(v["contacts"].as_u64()?, "contact"), count(v["open_deals"].as_u64()?, "open deal"))),
        "search_crm" => Some(count(len("results")?, "result")),
        "list_deals" => Some(count(v["total"].as_u64()?, "deal")),
        "list_drafts" => Some(count(len("drafts")?, "draft")),
        "draft_email" | "draft_meeting" => Some("Waiting for you".into()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn thinking_and_steps_keep_their_order_name_and_result() {
        let mut t = Trace::default();
        t.think("First I look ");
        t.think("at the source.");
        let tool = "mcp_swytchflow_crm_overview";
        assert_eq!(t.tool("c1", tool, tool, "running").unwrap().text, "Look at the CRM");
        let (id, s) = t.answered("crm_overview", Ok(&json!({"contacts": 1204, "open_deals": 1, "next_tasks": [{"title": "Taxes"}]}))).unwrap();
        assert_eq!(id, "c1");
        assert!(s.outcome.as_deref().unwrap()== "1,204 contacts, 1 open deal", "{s:?}");
        // Hermes' end event has no label: the name must not turn into the raw tool name.
        assert_eq!(t.tool("c1", tool, "", "completed").unwrap().text, "Look at the CRM");
        t.think("Now the plan.");
        let steps = t.done();
        assert_eq!(steps.iter().map(|s| s.kind.as_str()).collect::<Vec<_>>(), ["thinking", "tool", "thinking"]);
        assert_eq!(steps[0].text, "First I look at the source.");
        assert_eq!(steps[1].status, "completed");
        assert!(!format!("{steps:?}").contains("Taxes"), "no record titles in the trace");
    }

    #[test]
    fn a_refused_step_stays_failed_with_its_reason() {
        let mut t = Trace::default();
        t.tool("c1", "mcp_swytchflow_draft_email", "", "running");
        t.answered("draft_email", Err("There is no contact with that id.")).unwrap();
        let s = t.tool("c1", "mcp_swytchflow_draft_email", "", "completed").unwrap();
        assert_eq!((s.status.as_str(), s.outcome.as_deref()), ("failed", Some("There is no contact with that id.")));
    }

    #[test]
    fn two_calls_of_one_tool_get_their_own_answers() {
        let mut t = Trace::default();
        t.tool("a", "search_crm", "", "running");
        t.tool("b", "search_crm", "", "running");
        assert_eq!(t.answered("search_crm", Ok(&json!({"results": [1]}))).unwrap().0, "a");
        assert_eq!(t.answered("search_crm", Ok(&json!({"results": [1, 2]}))).unwrap().0, "b");
        assert!(t.answered("search_crm", Ok(&json!({"results": []}))).is_none());
        let s = t.done();
        assert_eq!(s[0].outcome.as_deref(), Some("1 result"));
        assert_eq!(s[1].outcome.as_deref(), Some("2 results"));
    }

    #[test]
    fn long_thinking_is_cut_and_every_tool_has_a_name() {
        let mut t = Trace::default();
        for _ in 0..50 {
            t.think(&"x".repeat(1000));
        }
        assert_eq!(t.done()[0].text.len(), MAX_THINKING);
        for tool in crate::mcp::tools().as_array().unwrap() {
            let name = tool["name"].as_str().unwrap();
            assert!(title(name).is_some(), "{name} needs a name for the chat");
        }
    }
}
