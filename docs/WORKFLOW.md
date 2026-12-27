# Transition catalogue

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Independent state machines
- Offer · draft → reviewed → issued → accepted, declined or expired. A counteroffer points to its predecessor. An accepted offer changes only by agreed amendment.
- Work · planned → blocked or active → in review → delivered → closed. A hold records cause and previous state. Reopening requires an explicit reason. Unpaid amounts remain visible after archive.
- Artifact · draft → submitted → accepted or changes requested. A revision is a new artifact version. A stale acceptance cannot transfer to a later digest.
- Action · proposed → waiting → approved → queued → dispatching → confirmed, rejected or unknown. Denial and expiry end unsent proposals. Unknown requires reconciliation. A manual handoff is a different result from confirmation.
- Collection · issued → partially allocated → settled. Distinguish disputes, credits and processor settlement as separate events. See [Money, documents and reconciliation](FINANCE.md).

## Invalidation
Changing a scoped input invalidates dependent unsent approvals. Show the dependency chain, stale versions and reason. Preserve completed effects and attach a correction proposal. A policy or membership change triggers a fresh check even when all content bytes remain identical.

## Terminal evidence
A completed task needs evidence appropriate to its type. An export has a manifest, a send has a receipt, a meeting has an outcome and a payment has an allocation and source. Never promote a local intent to a remote success. See [Workflow specification v1](schema/workflow-spec.v1.md) and [Approval contract](APPROVALS.md).

Research question · [R18 · Process models](research/R18.md)

## Referenced from
[Documentation ownership and change control](DOCS.md) · [01 · Offline engagement](phases/P01.md) · [Acquisition and customer relationships](CRM.md) · [Case to API and research index](TRACEABILITY.md) · [R18 · Process models](research/R18.md)
