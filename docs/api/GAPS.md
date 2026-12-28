# Contract readiness and unresolved surfaces

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

Procedure proposals for C01 through C08 · [Gap dispositions · 11 product and 8 contract items](../sprints/D0-GAPS.md). Proof remains outstanding.

## Scope of this version
The catalogue models application use cases. A mapping to an operation means that operation participates in the case. It does not establish complete transport coverage. In particular, do not infer an implemented endpoint from the existence of a fixture.

## Before freezing version 1
- C01 · choose hosted session issuance, renewal, portal exchange, anti-forgery and proof-of-presence mechanisms. Define step-up expiry and single-use binding. Test a stolen or forwarded invite.
- C02 · provide document rendering, detail and download response shapes, secure file staging and resumable transfer contracts. Current routes reference existing scoped handles.
- C03 · document provider-specific methods, event signatures, callback payloads, actual error taxonomy and billing tiers against pinned versions. No governed method is live-confirmed.
- C04 · freeze the field-level permission matrix for every response, reconcile typed preview details with the readable summary and define privacy-safe logs.
- C05 · validate storage migrations, key rotation, isolation, partial uniqueness, ledger constraints and event retention against both engines. A schema inventory cannot prove any of these.
- C06 · define detailed business-specific mutations for line edits, stock receipt, case resolution, appointment cancellation, plan correction, consent export and final offboarding before enabling those workflows.
- C07 · fix maximum retry and idempotency retention horizons by provider. Keep unresolved operations protected until reconciled, regardless of key age.
- C08 · complete trace-level integration tests per [Case to API and research index](../TRACEABILITY.md). Select an explicit compatibility window and deprecation policy. Publish a client compatibility result for every supported version.

These are design gaps. [Open questions and release blockers](../GAPS.md) tracks broader release risks.

## Sprint 00 review
[Sprint 00 · decision record](../sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](../sprints/D0-GAPS.md) · [Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Research review · what changed and what remains](../research/D0-REVIEW.md)

## Referenced from
[Gap dispositions · 11 product and 8 contract items](../sprints/D0-GAPS.md) · [Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Sprint-wise development plan](../SPRINTS.md) · [Sprint 00 · planning review only](../sprints/SP00.md) · [SP01 · Local workspace](../sprints/SP01.md) · [SP02 · Import and recovery](../sprints/SP02.md) · [SP03 · Rates and contacts](../sprints/SP03.md) · [SP04 · Enquiry and availability](../sprints/SP04.md) · [SP05 · Quote and acceptance](../sprints/SP05.md) · [SP06 · Commitments and delivery](../sprints/SP06.md) · [SP07 · Offline closeout](../sprints/SP07.md) · [SP08 · Bilingual evidence intake](../sprints/SP08.md) · [SP09 · Source-backed proposals](../sprints/SP09.md) · [SP10 · Equivalent manual and agent flows](../sprints/SP10.md) · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [SP12 · First governed message](../sprints/SP12.md) · [SP13 · Retention and attribution](../sprints/SP13.md) · [SP14 · Scoped teams and hosting](../sprints/SP14.md) · [SP15 · Time, series and scope](../sprints/SP15.md) · [SP16 · Client review and continuity](../sprints/SP16.md) · [SP17 · Source to creative draft](../sprints/SP17.md) · [SP18 · Review and final export](../sprints/SP18.md) · [SP19 · Destination control](../sprints/SP19.md) · [SP20 · Community and repurposing](../sprints/SP20.md) · [SP21 · Invoices and collections](../sprints/SP21.md) · [SP22 · Refunds and disputes](../sprints/SP22.md) · [SP23 · Expenses and close](../sprints/SP23.md) · [SP24 · Forecast and accountant handoff](../sprints/SP24.md) · [SP25 · Voice notes and reception](../sprints/SP25.md) · [SP26 · Live call handoff](../sprints/SP26.md) · [SP27 · Support and renewal](../sprints/SP27.md) · [SP28 · Shop operations](../sprints/SP28.md) · [SP29 · Cross-profession validation](../sprints/SP29.md) · [SP30 · Operational cost and reporting](../sprints/SP30.md) · [SP31 · Incidents and disaster recovery](../sprints/SP31.md) · [SP32 · Exit and public release](../sprints/SP32.md) · [Open questions and release blockers](../GAPS.md) · [Delivery plan and build status](../PLAN.md) · [Technical design entry point](../architecture/INDEX.md) · [API conventions and transport bindings](README.md) · [Case to API and research index](../TRACEABILITY.md)
