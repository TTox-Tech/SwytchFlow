# LLD · execution sequences

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Quote to agreement
1. Coordinator reads the project revision and freezes the confirmed rate and line quantity. Application validates party and scope, computes totals with checked arithmetic and commits quote plus lines.
2. Owner reviews the exact rendered edition. Issue consumes the current validator. An issued quote is immutable. Delivery and acceptance remain separate.
3. Record signatory, evidence, digest and applicable edition. Reject late acceptance of a superseded document. Bind the active agreement and create dependent commitments under scoped transactions.
4. A revised price creates a successor quote. On accepted change, supersede pending reminders and schedule a review of issued financial records. Keep earlier deliveries and posted entries.

## Agent proposal to observed provider result
1. The agent receives scoped observations and returns a proposed intent. Rust resolves local references and computes the preview. A missing field yields a question and no external call.
2. A trusted human surface obtains current preview and validator. Approval checks actor, role, step-up requirement, canonical content and expiry. The same actor must still be authorized at execution.
3. The writer consumes the decision once, reserves cost and any refund capacity, appends command, operation, job, outbox and audit intent, then commits. Only then return queued.
4. The worker acquires the lease, confirms generation and current permissions, records the attempt and crosses the provider gate. A response arriving after lease loss cannot overwrite a newer result. Store it as evidence for reconciliation.
5. On callback, verify provenance before accepting the event. The same provider object may emit several distinct events. Apply only one business transition per logical effect. Emit UI changes after commit.

## Recovery after a crash
Before local commit, a repeated command with the same identity can re-enter validation. After queue commit, return the existing job. After dispatch intent without receipt, reconcile even if the worker thinks no bytes left the process. After receipt commit but before UI acknowledgement, replay the local result. No crash window grants a second approval.

## Portal review
A short-lived grant resolves one review and party. The server loads the artifact digest, current grant and expiry. It persists version-bound feedback and an event together. If publication has already occurred, a correction becomes another workflow, with a separate receipt. See [Transaction boundaries and race tests](../database/TRANSACTIONS.md).

## Referenced from
[High-level design](HLD.md) · [Technical design entry point](INDEX.md) · [Transaction boundaries and race tests](../database/TRANSACTIONS.md)
