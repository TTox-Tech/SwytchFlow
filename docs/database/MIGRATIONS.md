# Database evolution and parity

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## First-use correction
The M groups below are logical groupings only. Before SP07 the offline subset needs agreement-linked payments and stable receipt evidence. It must not require an issued invoice, hosted connection or completed ledger module. Deploy prerequisite keys before their dependants. Rehearse opening older agreement receipts when invoicing is activated in SP21.

## Evolution order
M01 creates workspace identity, role bindings, audit and version tracking. M02 adds commercial and evidence roots. M03 adds assets, hosted review and execution accounts. M04 adds ledger, spend and reconciliation. M05 adds profession-specific inventory and voice data. These are design groups. Generate the actual dependency order from the reference graph, creating cyclic constraints after their endpoints where supported. Never deploy an unresolved reference.

## Change discipline
Record migration number, immutable fingerprint, compatible application range and applied revision. Before a change run a consistent backup and integrity check. Add compatible fields first. Backfill in stable key batches with a checkpoint and counts. Validate both old and new readers before activation. Fail closed if the reader cannot preserve unknown authority fields. Do not rewrite issued documents to match a new schema.

## SQLite and PostgreSQL parity
Require foreign-key enforcement on every local connection. Verify pooled tenant isolation after rollback and connection reuse when hosted. Compare the same synthetic command trace across engines for canonical amounts, timestamps, uniqueness, idempotency, ordered locking and refused cross-workspace relationships. Test uniqueness when optional key fields are null with dedicated partial indexes. Manual payment identifiers require a separate scoped uniqueness rule independent of nullable account IDs.

## Backup and restore
Include schema revision, event cutoff, object manifest and recovery-key references. Verify all object hashes, foreign keys, audit continuity and open reservations. Rebuild derived metrics and balances from their source rows. Do not enable dispatch before [Reliability, incidents and business exit](../RECOVERY.md). No migration or parity trial has run.

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Quality requirements and release proof](../NFR.md) · [Database schema guide](README.md)
