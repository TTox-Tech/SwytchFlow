# Provider capability register

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

All rows start unverified for this product. The intended provider is a research target. No new method has been verified against a pinned CLI in this planning edition.

## Routes and fallback
- Messages and calendar · resolve identity, thread status, send and delivery or booking lookup. Fallback to message draft and calendar export.
- Files · list with pagination, inspect metadata, copy or upload and verify. Fallback to local artifact manifest.
- Social distribution · validate account, visibility, upload, schedule and processing status. Fallback to destination package.
- Payment · hosted link, payment lookup, settlement, original-source refund and status. Fallback to externally checked records with visible evidence grade.
- Calls · real-time media, interruption, transfer and termination control. Fallback to permissioned local notes or a callback task.
- Remote inference · model request, terms, region, scope and spend. Fallback to local templates. Remote access never bypasses the gate.

## Capability card before enablement
Record official catalogue name and version, tested CLI digest, scopes, request limits, data categories, billing units, quota, available regions, latency limit, denial policy, allowed inputs, idempotency, lookup, callback and expiry. Require both allow and deny fixtures plus a sandbox receipt. An ordinary policy approval does not replace provider entitlement. See [Swytchcode authorization investigation](SWYTCHCODE-OAUTH-REPORT.md), [Policy change ledger](../policies/CHANGES.md) and [Cost and quota control](COSTS.md).

## Referenced from
