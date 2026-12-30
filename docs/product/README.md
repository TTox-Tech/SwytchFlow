# SwytchFlow product plan

[Agentic workspace and security release gates](WORKSPACE-REVIEW.md)

SwytchFlow is a CRM for any business. Records stay on the owner's computer, an AI assistant can
work in them, and nothing leaves until a person approves it.

**Status, 29 December 2026.** Sprints 1, 2, 4, 5, 6 and 7 are on `main`, with the installers of Sprint 9
(SF-09.3, not signed yet). The rest is a plan: 7 phases, 35 sprints, 134 tickets. Sprint 3 waits for a test
Gmail and the owner's computer, and Sprint 8 for Sprint 3 and payment test keys. The owner approved mockup A,
"Desk", on 28 December: see [DESIGN.md](DESIGN.md).

The older `SP01` to `SP32` plan ([PLAN.md](../PLAN.md), [SPRINTS.md](../SPRINTS.md)) is replaced by this one. Its
offline pilot in `src/`, `ui/` and `examples/` is no longer built.

| File | What it holds |
|---|---|
| [TICKETS.md](TICKETS.md) | Every phase, sprint, ticket and sub-task. One sub-task is one commit |
| [FEATURES.md](FEATURES.md) | Every feature: built, half built or missing, and its sprint |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Modules, data design, algorithms, the no N+1 rules and speed budgets |
| [STANDARDS.md](STANDARDS.md) | Coding, commit and review rules, taken from SwytchDrive |
| [CREATOR-OS.md](CREATOR-OS.md) | One campaign posted to Instagram, YouTube, LinkedIn and X, each in its own format |
| [APPS.md](APPS.md) | How Gmail, Calendar, Slack, payments and WhatsApp connect, and the rules by country |

## How work is sized

- A sprint fits one 5-hour usage window, or two at most.
- A ticket is a feature a person can try. It has a "Done when" check.
- A sub-task is one atomic commit.
- Each sprint is one pull request. The next sprint starts when its tests pass. Only the owner merges.
