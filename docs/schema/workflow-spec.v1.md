# Workflow specification v1

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

This is a human-readable contract for planning. No machine validator exists. The earlier migration format remains separate.

## Required fields
- schema · fixed major version 1. Unknown action or unsupported version fails closed.
- subject · workspace, project or order reference, expected revision and opaque logical request ID. Actor identity comes from a trusted session.
- action · enumerated kind with an explicit local or governed effect. Target account and recipient references are mandatory for sends. Never infer them from untrusted content.
- evidence · immutable source versions, confirmations and supporting rights. Each external artifact includes an exact digest.
- schedule · immediate or explicit instant with zone. State whether the local owner or a verified remote scheduler is responsible.
- limits · maximum permitted cost, currency, expiry and time budget. Missing cost for a paid action requires explicit resolution.
- policy · version, applicable rule and intended capability. The runtime resolves real provider references privately.
- prerequisites · ordered constraints with failure reasons and next steps. Reject cycles or missing dependencies.

## Derived fields
Compute rendered payload, content fingerprint, approval reference and effect receipt inside trusted code. Reject additional authority fields in input. Preserve prior fixtures for compatibility. See [Example A · local quote](examples/local-quote.md) and [Example B · governed handoff](examples/governed-handoff.md).

## Referenced from
[SwytchDrive reference coverage](../COVERAGE.md) · [Transition catalogue](../WORKFLOW.md) · [Example A · local quote](examples/local-quote.md) · [Example B · governed handoff](examples/governed-handoff.md) · [Interface contracts](../API.md)
