# SwytchFlow product plan

SwytchFlow is a CRM for any business. Records stay on the owner's computer, an AI assistant can
work in them, and nothing leaves until a person approves it.

**Status, 28 December 2026.** Day 1 of the beta is built on `feat/crm-desktop` (pull request 3). The
rest is a plan: 7 phases, 35 sprints, 134 tickets. The owner approved mockup A,
[Desk](https://claude.ai/artifact/4nakkvZWTNYsBsxM5Lezv4) (still private to the owner), on 28 December, and
Sprint 1 is built on `feat/records-foundation` (pull request 5),
Sprint 2 on `feat/desk-ui` (pull request 6), Sprint 4 on `feat/contacts` (pull request 7),
Sprint 5 on `feat/deals` (pull request 8) and Sprint 6 on `feat/today` (pull request 9). None is merged.
Sprint 3 waits for a test Gmail and the owner's computer. The approved design is in [DESIGN.md](DESIGN.md).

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
