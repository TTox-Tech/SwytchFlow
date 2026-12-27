# SwytchFlow handbook

[Run the desktop](../README.md#linux-desktop) · [What works](STATE.md) · [Build order](PLAN.md) · [Full index](INDEX.md)

SwytchFlow is a business workspace for independent professionals and small teams. The first Linux pilot lets an owner set up a workspace, switch brands, review a contact layout and try synthetic examples. Use synthetic data only. The longer product journey connects intake, client work, delivery and collection.

## Start with a question

| Question | Read first | Go deeper |
|---|---|---|
| Can I try it offline? | [Pilot walkthrough](PILOT.md) | [Screenshots](../README.md#linux-desktop) · [Recovery limits](PILOT.md#troubleshooting) |
| What does the product cover? | [Brief](BRIEF.md) · [PRD](PRD.md) | [Modules](MODULES.md) · [Requirements](REQUIREMENTS.md) · [Quality measures](NFR.md) |
| How would one job work? | [Paid project walkthrough](WALKTHROUGH.md) | [Customer lifecycle](crm/DESIGN.md) · [Manual and agent workflows](crm/WORKFLOWS.md) |
| What runs today? | [Runtime and storage](architecture/RUNTIME.md) | [Local commands](DESKTOP.md) · [Tests](STATE.md) |
| How should it scale? | [HLD](architecture/HLD.md) · [LLD](architecture/LLD.md) | [Sequences](architecture/SEQUENCES.md) · [Algorithms](ALGORITHMS.md) · [Topology](architecture/TOPOLOGY.md) |
| Which contracts are proposed? | [Hosted API](api/README.md) · [Schema](database/README.md) | [OpenAPI](api/openapi.json) · [Transactions](database/TRANSACTIONS.md) · [Migrations](database/MIGRATIONS.md) |
| Can a provider act? | [Integration choices](INTEGRATIONS.md) | [Capability evidence](REVIEW-10.md) · [Permission model](PERMISSIONS.md) · [Approvals](APPROVALS.md) |
| How do we verify a change? | [Contribution guide](../CONTRIBUTING.md) · [Testing](TESTING.md) | [Threat model](THREAT-MODEL.md) · [Security reporting](../SECURITY.md) · [Release gates](RELEASE.md) |
| Why was it planned? | [Decision log](DECISIONS.md) · [Research review](REVIEW-10.md) | [Study mappings](research/full-text-map.csv) · [Traceability](TRACEABILITY.md) |
| What comes next? | [Sprint plan](SPRINTS.md) · [SP02](sprints/SP02.md) | [Gaps](GAPS.md) · [Contract gaps](api/GAPS.md) · [Fixes](FIXES.md) |

## Reading the evidence

The runtime notes and [state](STATE.md) describe the SP01 implementation. Edition 10 pages retain design history, including earlier decisions about planning, names, reference repositories and unbuilt technologies. SwytchFlow is the selected name. A planned route, proposed table, provider listing or sprint acceptance test does not demonstrate that the feature runs.

The research snapshot records 47 full-text reviews among 299 entries. The [remaining ledger](research/remaining-10.csv) includes two screening exclusions. Review evidence relevant to each sprint before adopting its assumptions. No connector has execution authority in this pilot.
