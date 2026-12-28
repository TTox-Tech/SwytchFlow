# Verification strategy

**SP01 implementation** · [Runtime and tables](architecture/RUNTIME.md) · [Local operations](DESKTOP.md) · [Evidence](STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Evidence levels
Design means a written expectation. Fixture means deterministic synthetic state. Sandbox means a provider's controlled environment. Live means an authorized maintainer used the intended route with recorded evidence. Record environment, build, date and limits separately. No weaker proof implies a stronger one.

## Layers
1. Domain · property checks over version changes, money conservation, permitted transitions and deterministic formatting. Re-run minimized failing sequences.
2. Persistence · migration fixtures, tenancy, concurrent reservation, interrupted writes, restore and stale generation checks. Use a fake clock for expiry.
3. Integration · fake Swytchcode, allow and deny fixtures, reordered callbacks, duplicate effects, partial results, missing cost and authentication expiry.
4. End to end · reproduce [Paper rehearsal for a paid project](WALKTHROUGH.md) through manual and agentic paths. Verify durable records after restart and compare the actual effect ledger.
5. UX · keyboard, mixed-script, browser smoke, native desktop captures and client-width evidence. See [Accessibility acceptance](ACCESSIBILITY.md).
6. Operations · one-CPU workloads, bounded media, total disk loss rehearsal, stale snapshot and version downgrade. See [Hosted environment rehearsal](VM-ACCEPTANCE.md).
7. Release · dependency and integrity checks in [Build and supply-chain gates](DEVSECOPS.md). Authorized live verification is a separate maintainer gate. Automated tests never contact customer accounts.

## Test record
Use the U identifier from [Delivery plan and build status](PLAN.md), variant, initial state, injected condition, expected records, actual records, evidence grade, reviewer and residual uncertainty. A negative test must establish absence of forbidden effects, not merely a visible error. A skipped suite stays unverified.

## Technical references
[API exchanges and negative tests](api/EXCHANGES.md) · [Case to API and research index](TRACEABILITY.md)

## Delivery references
[Section 10 verification crosswalk](VERIFICATION.md) · [Quality requirements and release proof](NFR.md)

## Referenced from
