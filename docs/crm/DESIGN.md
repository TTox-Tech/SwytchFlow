# Customer management from inquiry to renewal

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Product acceptance
A solo operator can record a person and next action offline, with no company or model account. A creator can track sponsor, agency, approver and payer separately on one deal. A shop can find an order and its disputed collection. A team can transfer open promises with a preview of what the new owner can see. Keep labels configurable and offer a keyboard alternative to dragging deals. See [CRM workflows by mode](WORKFLOWS.md) and [SwytchDrive reference and adaptation](REFERENCE.md).

## Two paths through the same deal
Manual opens Customers, adds a person, links a referral, qualifies the inquiry and selects an existing payer. The operator saves a quote draft and a Friday reminder. No chat is visible. Agentic starts in Console with “Prepare a quote for the Friday shoot”. Ask for one missing field at a time. Two people with the same name require a choice between permitted records. Show the amount, currency, recipient, attachment version, account, cost and expiry before a send. Deny leaves the draft editable. Approval of a quote never approves a follow-up call.

## Rust application boundary
Both surfaces submit the same typed intent with workspace, opaque record references, expected revisions and proposed changes. Resolve actor from the authenticated context. Enforce scope before reading, including counts, autocomplete, timeline, export and model context. Save the step with the draft. Mode changes preserve identity and revision. An edit invalidates prior approval. Two editors starting at revision 7 produce one revision 8 and one conflict with a field comparison. Never silently overwrite a newer draft.

## Identity and lifecycle
Store people and organizations as parties. Use explicit roles with validity dates. A shared phone suggests candidates only. Link aliases reversibly and retain provenance, original communications and the stricter suppression on conflicts. Converting a qualified inquiry checks existing parties, ownership and pipeline version. Atomically persist one conversion, its deal and history. A repeated request returns the same deal. Reusing the key with different inputs fails. A second opportunity for the same person is legitimate. See [CRM · 25 tables](../database/CRM.md).

Open deals may pause with a review date, close lost with a reason or close won with evidence. Reopening retains prior close events. A win prepares delivery exactly once per accepted scope. A signed change creates a new version. A payment remains a separate reconciled event. A ticket, dispute or withdrawn consent can suspend a scheduled outreach. Recheck eligibility per recipient immediately before dispatch. A queued audience can shrink, never grow under the same approval.

## Failure and reporting
Persist approved work before calling Swytchcode. Enforce policy again at execution, isolate secrets and reconcile unknown outcomes before retry. No direct provider fallback. If the method is unavailable keep a local draft. Never report an unknown send as delivered. Revoke access on handover before rebuilding permitted search views. Archive locally without remote deletion.

Compute win rate from unique deals by last terminal outcome at the report cutoff, excluding reopened open deals and displaying the denominator. Separate forecast by currency and pipeline version. Show unweighted amounts where probabilities are missing. Never mix booked value with collected cash. For service targets freeze the applicable business calendar and record pause intervals.

## Review gates
Use identical fixture data for both modes. Compare normalized intents, validation errors, approvals and final audit events. Exercise same-name contacts, concurrent conversion, changed amount, revoked role, late opt-out, interrupted dispatch and duplicate webhook. Require zero unauthorized effects. Workflow links point to individual operations. Campaign dispatch, provider calls, cross-device recovery and rule execution still need end-to-end contract review and live evidence before release. See [Sprint 00 · decision record](../sprints/D0.md) and [CRM design evidence and limitations](SOURCES.md).

## Referenced from
[CRM workflows by mode](WORKFLOWS.md) · [SwytchDrive reference and adaptation](REFERENCE.md) · [Modules and features](../MODULES.md) · [Sprint 00 · decision record](../sprints/D0.md) · [SwytchFlow](../../README.md) · [Current state](../STATE.md) · [Product requirements document](../PRD.md) · [Sprint-wise development plan](../SPRINTS.md) · [Acquisition and customer relationships](../CRM.md) · [High-level design](../architecture/HLD.md) · [Low-level design](../architecture/LLD.md) · [Database schema guide](../database/README.md)
