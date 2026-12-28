# HLD · context, trust zones and deployment

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Context and authority
The operator controls business records. A client attests to a named artifact or commercial decision only. A provider attests to its own receipt. No one source supplies all three permissions. The desktop, scoped client portal and CLI feed application services. Only the authenticated workspace writer issues mutations. The proposal adapter cannot reach the worker or vault.

## Local profile
Operator → Tauri or CLI → typed application service → SQLite transaction → local projection and post-commit event. Media workers receive bounded input handles and a staging target. A file export finishes with a digest and manifest. The desktop needs no inbound port. With no connectivity the owner can review and export. Remote operations wait with their last confirmed status.

## Hosted profile
Member device or limited portal → authenticated ingress → scoped Rust service → PostgreSQL and workspace-owned object storage. The durable outbox feeds bounded workers → Swytchcode → approved provider. Verified inbound receipts travel through a separate ingress → scoped inbox → reconciler → outcome journal. Push notifications expose references for authorized re-read. A mobile client never sees another client's directory.

## Failure isolation and scaling
Separate interactive commands, reconciliation, rendering and voice capacity. Saturating the renderer must leave an emergency pause usable. Per-workspace spend reservations and concurrency caps limit noisy neighbours. Claim rows by ready time and generation. Start with database-backed queues. Require a measured queue-age or throughput failure before adding brokers or independent services. Keep authority, money and dispatch transitions together.

## Partition behaviour
Loss of writer connectivity permits draft forks only for hosted projects. Loss of model availability preserves manual entry. Loss of provider lookup freezes uncertain effects and their reservations. Loss of an object prevents delivery even if metadata exists. Loss of event delivery triggers a scoped resync. Recovery authority transfer is documented in [Optional hosting and deployment](../DEPLOY-VM.md). No active-active monetary writer is planned.

## Design targets to measure
Proposed trials cover 200k records, one CPU, bounded memory, interrupted renders and interactive list p95 under 250 ms on named hardware. Measure queue age and writer contention separately. Recovery point and recovery time commitments remain open pending owner evidence. See [Verification strategy](../TESTING.md).

## Referenced from
[Quality requirements and release proof](../NFR.md) · [High-level design](HLD.md) · [Technical design entry point](INDEX.md)
