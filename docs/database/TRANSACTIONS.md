# Transaction boundaries and race tests

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Ordering and isolation
Use short write transactions locally. For hosted writes scope tenant context to the transaction and take locks in deterministic order by resource class then ascending key. A transaction that aborts before any external attempt may retry with the same identity under a bounded policy. Never hold a write lock across network, rendering or user input. Keep timeouts and retries observable.

## TX01 · issue document
Lock the draft and series in a consistent order. Check expected revision, active profile, currency, frozen digest and permissions. Allocate a number and persist the issued version in the same transaction. A conflicting request cannot issue twice. A rollback must not expose a successfully issued number.

## TX02 · confirm facts
Lock semantic keys in order. Reject multiple competing values for a key in the confirmation batch. End the previous interval at the new effective instant and activate its successor atomically. Use a unique partial key for the open version and validate non-overlap of historical intervals. Reject stale draft revisions. Rebuild dependent previews after commit.

## TX03 · reserve a refund
Lock capture, active holds, approval and spend budgets in the documented shared order. Read amounts from the original capture currency. Compute available as captured less confirmed refunds, pending or unknown reserves and applicable dispute holds. A blocking dispute suspends the whole operation. If insufficient, fail without creating an operation. Otherwise consume authority, create refund reservation and outbox in one commit. Only authoritative failure releases capacity. Unknown outcomes stay reserved.

## TX04 · reconcile capture
Verify account and provider identity before matching. In one transaction, deduplicate business effect, apply eligible allocations, append balanced journal entries and mark inbox progress. A change in fee is a separate posting. Reordered notifications require lookup. Closed periods accept explicit later adjustments only.

## TX05 · work and stock
For bookings serialize changes by bookable resource and check intersection on the half-open interval. For stock lock location and SKU together and enforce on-hand minus held minus quarantined is at least requested units. Append the movement and update the balance projection atomically. Repeat releases must be idempotent.

## TX06 · recover a worker
Advance the lease generation and record the writer epoch before work. A stale generation cannot finalize. A claim that finds an existing dispatch attempt without a definitive receipt takes the reconciliation route. An expired lease is never proof of a failed provider operation. See [LLD · execution sequences](../architecture/SEQUENCES.md).

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Quality requirements and release proof](../NFR.md) · [SP01 · Local workspace](../sprints/SP01.md) · [SP02 · Import and recovery](../sprints/SP02.md) · [SP03 · Rates and contacts](../sprints/SP03.md) · [SP04 · Enquiry and availability](../sprints/SP04.md) · [SP05 · Quote and acceptance](../sprints/SP05.md) · [SP06 · Commitments and delivery](../sprints/SP06.md) · [SP07 · Offline closeout](../sprints/SP07.md) · [SP08 · Bilingual evidence intake](../sprints/SP08.md) · [SP09 · Source-backed proposals](../sprints/SP09.md) · [SP10 · Equivalent manual and agent flows](../sprints/SP10.md) · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [SP12 · First governed message](../sprints/SP12.md) · [SP13 · Retention and attribution](../sprints/SP13.md) · [SP14 · Scoped teams and hosting](../sprints/SP14.md) · [SP15 · Time, series and scope](../sprints/SP15.md) · [SP16 · Client review and continuity](../sprints/SP16.md) · [SP17 · Source to creative draft](../sprints/SP17.md) · [SP18 · Review and final export](../sprints/SP18.md) · [SP19 · Destination control](../sprints/SP19.md) · [SP20 · Community and repurposing](../sprints/SP20.md) · [SP21 · Invoices and collections](../sprints/SP21.md) · [SP22 · Refunds and disputes](../sprints/SP22.md) · [SP23 · Expenses and close](../sprints/SP23.md) · [SP24 · Forecast and accountant handoff](../sprints/SP24.md) · [SP25 · Voice notes and reception](../sprints/SP25.md) · [SP26 · Live call handoff](../sprints/SP26.md) · [SP27 · Support and renewal](../sprints/SP27.md) · [SP28 · Shop operations](../sprints/SP28.md) · [SP29 · Cross-profession validation](../sprints/SP29.md) · [SP30 · Operational cost and reporting](../sprints/SP30.md) · [SP31 · Incidents and disaster recovery](../sprints/SP31.md) · [SP32 · Exit and public release](../sprints/SP32.md) · [Low-level design](../architecture/LLD.md) · [Data dictionary and persistence](../DATA-MODEL.md) · [Technical design entry point](../architecture/INDEX.md) · [LLD · execution sequences](../architecture/SEQUENCES.md) · [API exchanges and negative tests](../api/EXCHANGES.md)
