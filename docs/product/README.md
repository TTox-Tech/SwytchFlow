# SwytchFlow product plan

SwytchFlow is a CRM for any business. Records stay on the owner's computer, an AI assistant can
work in them, and nothing leaves until a person approves it.

**Status, 28 December 2026.** Day 1 of the beta is built on `feat/crm-desktop` (pull request 3). The
rest is a plan. No new product code starts until the owner has approved the design mockup.

| File | What it holds |
|---|---|
| [TICKETS.md](TICKETS.md) | Every phase, sprint, ticket and sub-task. One sub-task is one commit |
| [FEATURES.md](FEATURES.md) | Every feature: built, half built or missing, and its sprint |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Modules, data design, algorithms, the no N+1 rules and speed budgets |
| [CREATOR-OS.md](CREATOR-OS.md) | One campaign posted to Instagram, YouTube, LinkedIn and X, each in its own format |

## How work is sized

- A sprint fits one 5-hour usage window, or two at most.
- A ticket is a feature a person can try. It has a "Done when" check.
- A sub-task is one atomic commit.
- Each sprint is one pull request. The next sprint starts when its tests pass. Only the owner merges.
