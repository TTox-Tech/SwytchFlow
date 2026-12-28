# Swytchcode authorization investigation

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Current finding
No live authorization run exists for the proposed business product. Do not transfer a migration connector's status. The following is a reproduction and evidence plan.

## Controlled scenarios
Use a maintainer-approved test identity only. Request one minimum scope, display the account and purpose, bind the authorization attempt to the initiating session and workspace and validate expiry. Rehearse denial, browser closure, duplicate callback, wrong workspace, expired request, revoked grant and reconnect to another account. Reject any account change that would silently redirect queued jobs.

## Evidence form
Capture CLI revision, provider category, timestamps, scope category, redacted correlation ID, expected outcome, observed UI, policy response and recovery. Never include codes, tokens, full redirect URLs, account IDs or raw payloads. Record unsupported routes in [Provider capability register](CONNECTORS.md) and incidents in [Defect history and lessons](FIXES.md).

## Referenced from
[SwytchDrive reference coverage](COVERAGE.md) · [06 · Distribution](phases/P06.md) · [Provider capability register](CONNECTORS.md) · [Case to API and research index](TRACEABILITY.md)
