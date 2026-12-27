# Recovery and error catalogue

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

Codes are proposed stable references. UI messages state the effect and next action. Error logs include a redacted correlation ID, stage and retry classification. Never show raw provider payloads.

- E01 Missing context · “Choose which client this belongs to.” Preserve the draft. Do not select a shared contact automatically.
- E02 Changed version · “The amount changed. Review the new quote.” Show a field diff. Discard the older authorization.
- E03 Permission lost · “This account can no longer send. Review access.” Keep queued work suspended.
- E04 Outcome unknown · “The provider may have received this. Check status before trying again.” Hold reservations. Open reconciliation.
- E05 Budget reached · “Paid steps paused. Review remaining allowance.” Offer local export. Do not silently switch providers.
- E06 Invalid amount · “Confirm the currency and amount.” Present original text and all candidates. Keep totals unissued.
- E07 Storage full · “Export paused. Choose a location with enough space.” Retain last verified output.
- E08 Rights expired · “Renew permission or choose another asset.” Explain the affected destination.
- E09 Conflicting edits · “Both copies changed. Compare versions.” Require explicit resolution of each sensitive field.
- E10 Unsupported action · “This connection cannot perform that action. Prepare a manual handoff.” Never create a fictitious receipt.
- E11 Recovery locked · “Check outstanding activity before resuming.” Keep restored state read-only until [Reliability, incidents and business exit](RECOVERY.md) passes.
- E12 Call transfer failed · “A person could not join. Would you like a callback?” Ask permission and offer text.

Permanent errors require a changed input. Retry only safe temporary failures under the original operation identity. [Interface contracts](API.md) owns result shape.

## Referenced from
[Documentation ownership and change control](DOCS.md) · [SwytchDrive reference coverage](COVERAGE.md) · [Paper rehearsal for a paid project](WALKTHROUGH.md) · [Interface contracts](API.md) · [User flows](UX-FLOWS.md) · [Intro and language guidance](../assets/brand/copy/README-intro.md) · [API conventions and transport bindings](api/README.md)
