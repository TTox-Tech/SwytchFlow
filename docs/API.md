# Interface contracts

**SP01 implementation** · [Runtime and tables](architecture/RUNTIME.md) · [Local operations](DESKTOP.md) · [Evidence](STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Common response
Return a local reference, current revision, state, allowed next actions, stable error when applicable and redacted correlation reference. Derive account and actor from the authenticated context. Reject unknown fields at authority boundaries. UI, CLI and agent proposals pass the same domain validators.

## Proposed operations
- Read workspace · scoped filters, cursor and bounded page size → records and snapshot revision. Repeat cursors consistently or invalidate after a changed scope.
- Propose · [Workflow specification v1](schema/workflow-spec.v1.md) input → preview, missing fields, cost range and invalidation reasons. No external side effect.
- Answer · proposal and field revision plus one value → revised preview. Secret entry returns only saved or rejected.
- Approve or deny · proposal digest, expected revision and authorized principal → receipt or conflict. No agent entry point.
- Start, pause, cancel or resume · job reference and generation → durable status and what remains reversible. Cancel cannot undo delivered effects.
- Observe and reconcile · operation and scoped evidence → confirmed, still unknown or escalated. Preserve competing evidence for review.
- Export · authorized scope, format and destination → manifest, count, exclusions and digest. Identify sensitive included fields before generation.

## Events and callbacks
Desktop emits revisioned updates for proposals, progress, blockers, receipts, spend and revocation after persistence. A gap in sequence triggers a fresh authorized snapshot. A webhook verifies original bytes, origin-specific signature and replay window, records a scoped inbox entry before acknowledging, handles duplicates and retrieves authoritative state through [Provider capability register](CONNECTORS.md) when needed. Errors follow [Recovery and error catalogue](ERRORS.md).

## Technical references
[API conventions and transport bindings](api/README.md) · [Operation directory](api/OPERATIONS.md) · [Push events, jobs and callback delivery](api/EVENTS.md) · [API exchanges and negative tests](api/EXCHANGES.md)

## Sprint 00 review
[Sprint 00 · decision record](sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](sprints/D0-GAPS.md) · [Four critical traces and contract corrections](sprints/CONTRACT-REVIEW.md) · [Research review · what changed and what remains](research/D0-REVIEW.md)

## Referenced from
