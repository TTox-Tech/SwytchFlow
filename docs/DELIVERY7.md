# Small deployment and future expansion

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Architecture
Keep one Rust application with separate modules for intent validation, permissions, execution, receipts and reporting. Use the existing persistence plan and transactional outbox. A hosted webhook receiver is optional and requires a separately verified trust boundary. Treat the provider registry as data. Do not create a service, UI or database per listing.

## Proposed data and API changes
- Reuse connections and connection_capabilities. Add campaign_targets keyed by workspace, campaign, account and placement with remote reference, revision, status and last verified time. Link immutable creative version and audience policy. Keep local draft ID separate from opaque remote IDs.
- Link existing spend_holds to approval digest, currency, maximum exposure and operation. Add daily observation records unique by target, provider time zone, day, attribution window and metric revision. Preserve corrections and mark delayed reports. Deduplicate conversions before joining payments. No new customer tracking without consent.
- Proposed operations · inspectCapabilities, previewCampaign, stagePaused, requestLaunch, requestPause, reconcileDelivery. Mutations require expected revision and idempotency key. Fail stale plans with a comparison, deny missing entitlement and return pending on ambiguous provider outcomes. These are design proposals outside the existing API count.

## DevOps
- On every registry review compare exact names, stable IDs where available, scopes, pricing, payload shape and policy. New entries stay disabled. Changed permissions invalidate prior approvals. Keep the last signed compatible catalog for reading and block unsafe writes. Never auto-upgrade provider access.
- Test fake callbacks, duplicated receipts, rate limits, out-of-order updates, secret redaction, budget races and crashes in CI. Keep sandbox credentials separate. No real ad spend in automated tests. Pin dependencies, retain provenance and sign releases under maintainer control.
- Roll out to one opted-in workspace in read-only mode. Then enable paused drafts. Launch requires independent evidence. Track unknown effects, callback lag, authorization failures, spend freshness and mismatches. On incident, freeze writes, reconcile in-flight actions and confirm external campaign state before rollback. Rolling back a binary does not pause live ads.
- Keep only the connectors actually used in a workspace visible. Show business outcomes first with cost, uncertainty and next decision. Evaluate differentiation by time from inquiry to paid job, missed follow-ups, unauthorized effects, reconciliation time and portability after switching agents. Compare against the same job done manually. No claim of competitive superiority without results.

## Referenced from
[The plan in one minute](BRIEF.md) · [Provider evidence and review routes](PROVIDER-REVIEW.md) · [CRM connections and payment choices](INTEGRATIONS.md) · [SwytchFlow](../README.md) · [Current state](STATE.md) · [Product requirements document](PRD.md) · [Sprint-wise development plan](SPRINTS.md) · [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP19 · Destination control](sprints/SP19.md) · [SP20 · Community and repurposing](sprints/SP20.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP30 · Operational cost and reporting](sprints/SP30.md) · [SP31 · Incidents and disaster recovery](sprints/SP31.md) · [Delivery plan and build status](PLAN.md) · [Acquisition and customer relationships](CRM.md) · [High-level design](architecture/HLD.md) · [Low-level design](architecture/LLD.md) · [Database schema guide](database/README.md)
