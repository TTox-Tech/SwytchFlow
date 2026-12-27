# Screen and interaction specification

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Main surfaces
- Today · waiting on me, waiting on client, money due and uncertain outcomes. Show the nearest deadline and cause. An empty workspace offers one sample. Quiet hours group nonurgent work.
- Inbox · source excerpt, contact relationship and next step. Shared numbers open a context chooser. No inferred identity selected.
- Clients · organization, roles, contact history, permissions, agreement and balance. Internal notes are clearly separated from the client preview.
- Work · milestones, dependency warnings, promises, activity and version history. An unsatisfied prerequisite links to its resolution.
- Studio · immutable source list, timeline, edit suggestions, caption review and export status. A missing file links to a controlled relink flow.
- Calendar · local zone, availability, deadlines and execution responsibility. Distinguish a reminder from a remotely confirmed booking.
- Money · invoiced, captured, settled, allocated and disputed. Select a figure to inspect its supporting records and missing evidence.
- Support · severity, policy version, response due, case owner and linked remedy.
- Reports · period, source, sample count, exclusions and drill-down. Show incomplete data rather than false zeroes.
- Settings · roles, language, provider accounts, scopes, budget, history, export, backup and session revocation.

## Shared components
An approval card displays the exact destination, content preview, changed fields and cost. On stale input replace Approve with Review changes. Keep refusal keyboard-accessible. Progress displays stage, units, unknown totals and why work stopped. Cancel states which effects already occurred. Avoid fictitious precision on ETA.

## Responsive layout
On narrow screens use one reading column, explicit section labels, non-obscuring composer and natural document scroll. Move complex tables into labelled, keyboard-reachable regions. Restore focus after dialogs. [Accessibility acceptance](../ACCESSIBILITY.md) owns proof. [Provisional visual language](../../assets/brand/BRAND.md) owns visual defaults.

Research question · [R02 · Interruptions](../research/R02.md)

## Referenced from
