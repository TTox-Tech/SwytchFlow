# Reliability, incidents and business exit

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Operating controls
Provide durable pause switches per workspace, connector and job. Surface oldest queue age, lease generation, pending approvals, unknown effects, spend drift, missing receipts and last verified backup. Persist a stop before interrupting workers. Recheck it at dispatch.

## Unknown effect
Keep the original operation and reservation. Compare authoritative evidence using an allowed lookup. Confirm an identified receipt exactly once. A verified refusal can release the reservation. If neither outcome is known, escalate to an owner with evidence and leave the uncertain amount reserved. Never create a fresh operation simply to escape uncertainty.

## Restore drill
Snapshot the database consistently with artifact inventory, configuration, approved key recovery material and format versions. Store secrets separately. Rehearse restoration on a blank isolated profile. Verify counts, digests, references, currency totals and audit continuity. Reconcile effects newer than the backup before enabling one writer. Record elapsed recovery time and the oldest missing confirmed record. Determine acceptable loss and recovery objectives with pilot owners before launch.

## Incident and closure
Contain affected dispatch, preserve redacted evidence, appoint one accountable responder, assess impacted people and reconcile records. Require a regression case, verified remedy and authorized communication plan before resuming. On closure disable renewals and scheduled work, assign disputes, export readable records and a structured manifest, revoke access and record unresolved obligations. Apply [Data and communication lifecycle](PRIVACY.md) to retained information.

Research question · [R19 · Recovery](research/R19.md)

Research question · [R30 · Failure testing](research/R30.md)

## Referenced from
