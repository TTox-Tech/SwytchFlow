# Access matrix

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Effective access
Intersect current membership, assigned workspace, permitted branches, project assignment, resource sensitivity, explicit action and current policy. Missing context denies scoped operations. Recheck at read, preview, approval and execution. Apply the same filter to counts, suggestions, exports, notifications and search.

- Owner · policy, membership, exact external approval and finance oversight. Require a fresh identity check for refunds and ownership transfer.
- Coordinator · scoped contacts, quotes, assignments and internal scheduling. No implicit financial approval or cross-branch rights.
- Contributor · assigned brief, permitted assets, local drafts and time entries. No margins or unrelated contacts.
- Finance · reconciliation, invoices and refund proposals. No authority to approve their own refund proposal.
- Contractor · selected artifacts and deliverables until expiry. No full workspace directory.
- Client · scoped review, comment or version acceptance as explicitly granted.
- Agent · redacted reads and proposals within the current context. No secrets, authorization or arbitrary execution.

## Separation tests
A client who is also a supplier must choose a context. A contractor cannot see internal costs through an export. A revoked user's queue becomes blocked. An owner who is the only operator follows the explicit solo confirmation path. [Client review and team handoff](PORTAL.md) defines handoff.

Research question · [R27 · Authorization](research/R27.md)

Research question · [R35 · Delegation](research/R35.md)

## Referenced from
[Documentation ownership and change control](DOCS.md) · [Quality requirements and release proof](NFR.md) · [04 · People and delivery](phases/P04.md) · [08 · Calls and reception](phases/P08.md) · [09 · Additional professions](phases/P09.md) · [10 · Operations and exit](phases/P10.md) · [Cross-module impact register](BOUNDARIES.md) · [Client review and team handoff](PORTAL.md) · [Approval contract](APPROVALS.md) · [Threat model and safety case](THREAT-MODEL.md) · [Identity · 13 tables](database/IDENTITY.md) · [Case to API and research index](TRACEABILITY.md) · [R27 · Authorization](research/R27.md) · [R35 · Delegation](research/R35.md)
