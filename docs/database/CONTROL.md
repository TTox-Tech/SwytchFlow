# Control · 24 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Low-level design](../architecture/LLD.md).

## connections

Secret handle only, no token.

- Fields · brand_id id → brands · provider text · alias text · secret_handle protected reference · scope_version count · status text · verified_at instant?

- Unique (workspace_id, brand_id, alias)

- Operation touchpoints · inspectConnection [API 06 · Distribution](../api/OP06.md)

## policy_versions

Pin policy at preview and recheck at dispatch.

- Fields · digest digest · effective_at instant · reviewer_id id → principals

- Unique (workspace_id, digest)

- Operation touchpoints · createProposal [API 02 · Assisted intake](../api/OP02.md)

## proposals

Immutable preview per revision.

- Fields · subject protected reference · subject_revision count · requester_id id → principals · action text · input structured · digest digest · policy_id id → policy_versions · expires_at instant · state text

- Index (workspace_id, state, expires_at)

- Operation touchpoints · createProposal [API 02 · Assisted intake](../api/OP02.md), getProposal [API 02 · Assisted intake](../api/OP02.md), answerQuestion [API 02 · Assisted intake](../api/OP02.md), decideProposal [API 02 · Assisted intake](../api/OP02.md)

## proposal_evidence

Reject changed dependency.

- Fields · proposal_id id → proposals · source_id id → sources · source_revision count

- Unique (workspace_id, proposal_id, source_id)

- Operation touchpoints · createProposal [API 02 · Assisted intake](../api/OP02.md), answerQuestion [API 02 · Assisted intake](../api/OP02.md)

## decisions

One terminal human decision per preview.

- Fields · proposal_id id → proposals · actor_id id → principals · digest digest · verdict text · expires_at instant

- Unique (workspace_id, proposal_id)

- Operation touchpoints · decideProposal [API 02 · Assisted intake](../api/OP02.md), enqueueAction [API 03 · Client acquisition](../api/OP03.md)

## commands

Return prior result on identical retry.

- Fields · actor_id id → principals · request_key text · fingerprint digest · operation_name text · subject protected reference · response_ref protected reference? · state text

- Unique (workspace_id, actor_id, request_key)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md)

## operations

Single use approval for one logical effect.

- Fields · command_id id → commands · decision_id id → decisions · account_id id? → connections · external_key protected reference · state text · generation count

- Unique (workspace_id, decision_id) · Unique (workspace_id, command_id)

- Operation touchpoints · withdrawConsent [API 00 · Portable workspace](../api/OP00.md), enqueueAction [API 03 · Client acquisition](../api/OP03.md), controlJob [API 03 · Client acquisition](../api/OP03.md), reconcileAction [API 03 · Client acquisition](../api/OP03.md), getOperation [API 03 · Client acquisition](../api/OP03.md)

## jobs

Claim atomically and fence stale writers.

- Fields · command_id id → commands · operation_id id? → operations · stage text · state text · ready_at instant · generation count · lease_until instant? · progress count

- Index (workspace_id, state, ready_at, id) · Unique (workspace_id, command_id)

- Operation touchpoints · stageImport [API 00 · Portable workspace](../api/OP00.md), commitImport [API 00 · Portable workspace](../api/OP00.md), createBackup [API 00 · Portable workspace](../api/OP00.md), inspectRestore [API 00 · Portable workspace](../api/OP00.md), exportManifest [API 01 · Offline engagement](../api/OP01.md), extractFacts [API 02 · Assisted intake](../api/OP02.md), enqueueAction [API 03 · Client acquisition](../api/OP03.md), getJob [API 02 · Assisted intake](../api/OP02.md), controlJob [API 03 · Client acquisition](../api/OP03.md), reconcileAction [API 03 · Client acquisition](../api/OP03.md), renderArtifact [API 05 · Creative production](../api/OP05.md), prepareClosure [API 10 · Operations and exit](../api/OP10.md)

## attempts

Persist dispatch intent before transmission.

- Fields · operation_id id → operations · sequence count · generation count · started_at instant · ended_at instant? · outcome text

- Unique (workspace_id, operation_id, sequence)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md)

## receipts

Distinguish provider event from business effect.

- Fields · operation_id id → operations · account_id id → connections · provider_ref protected reference · kind text · grade text · observed_at instant

- Unique (workspace_id, account_id, provider_ref, kind)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md), getOperation [API 03 · Client acquisition](../api/OP03.md)

## inbox

Deduplicate authenticated events.

- Fields · account_id id → connections · event_key protected reference · received_at instant · verified_digest digest · processed_at instant?

- Unique (workspace_id, account_id, event_key)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md)

## outbox

Only committed rows may dispatch.

- Fields · command_id id → commands · job_id id → jobs · available_at instant · state text

- Unique (workspace_id, command_id) · Index (workspace_id, state, available_at)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md)

## budgets

Independent scopes for currency and metered units.

- Fields · account_id id → connections · unit text · limit_value count · period_start instant · period_end instant

- Unique (workspace_id, account_id, unit, period_start)

- Operation touchpoints · getBudget [API 10 · Operations and exit](../api/OP10.md)

## spend_holds

Keep uncertainty reserved.

- Fields · budget_id id → budgets · operation_id id → operations · maximum count · state text

- Unique (workspace_id, budget_id, operation_id)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md), getBudget [API 10 · Operations and exit](../api/OP10.md)

## usage_events

Rebuild projections from stable usage identities.

- Fields · account_id id → connections · operation_id id? → operations · reference protected reference · unit text · quantity count · observed_at instant

- Unique (workspace_id, account_id, reference, unit)

- Operation touchpoints · getBudget [API 10 · Operations and exit](../api/OP10.md)

## dispatch_holds

Null account means workspace-wide hold.

- Fields · account_id id? → connections · reason text · actor_id id → principals · released_at instant?

- Index (workspace_id, account_id, released_at)

- Operation touchpoints · suspendDispatch [API 10 · Operations and exit](../api/OP10.md)

## events

Scoped catch-up stream.

- Fields · sequence count · subject protected reference · version count · kind text · command_id id → commands · occurred_at instant

- Unique (workspace_id, sequence) · Index (workspace_id, subject, version)

- Operation touchpoints · listEvents [API 02 · Assisted intake](../api/OP02.md), getTimeline [API 01 · Offline engagement](../api/OP01.md)

## audit_log

Use existing audit mechanism.

- Fields · sequence count · event_id id → events · previous_digest digest · digest digest · actor_id id → principals

- Unique (workspace_id, sequence) · Unique (workspace_id, event_id)

- Operation touchpoints · Internal or derived state. See [Low-level design](../architecture/LLD.md).

## snapshots

Bind recovery point to verified artifacts.

- Fields · manifest_id id → objects · cutoff count · format_version count · state text

- Index (workspace_id, cutoff)

- Operation touchpoints · createBackup [API 00 · Portable workspace](../api/OP00.md), inspectRestore [API 00 · Portable workspace](../api/OP00.md), prepareClosure [API 10 · Operations and exit](../api/OP10.md)

## reports

Derived values with evidence watermark.

- Fields · metric text · period_start instant · period_end instant · cutoff count · exclusions count · payload structured

- Index (workspace_id, metric, period_end)

- Operation touchpoints · getReport [API 02 · Assisted intake](../api/OP02.md)

## draft_versions

Conflict resolution preserves both parents in draft_merges.

- Fields · project_id id? → projects · parent_id id? → draft_versions · content_ref protected reference · digest digest · actor_id id → principals

- Index (workspace_id, project_id, created_at)

- Operation touchpoints · mergeDraft [API 04 · People and delivery](../api/OP04.md)

## draft_merges

Require distinct input versions.

- Fields · left_id id → draft_versions · right_id id → draft_versions · result_id id → draft_versions

- Unique (workspace_id, result_id)

- Operation touchpoints · mergeDraft [API 04 · People and delivery](../api/OP04.md)

## reconciliation_cases

Unknown results remain blocked.

- Fields · operation_id id → operations · evidence_id id? → sources · outcome text · reviewer_id id? → principals

- Index (workspace_id, operation_id, created_at)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md)

## resource_versions

Metadata registry for current strong validator.

- Fields · kind text · object_key protected reference · revision_no count · digest digest

- Unique (workspace_id, kind, object_key, revision_no)

- Operation touchpoints · readVersion [API 01 · Offline engagement](../api/OP01.md)

## Referenced from
[API 00 · Portable workspace](../api/OP00.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 02 · Assisted intake](../api/OP02.md) · [API 03 · Client acquisition](../api/OP03.md) · [API 04 · People and delivery](../api/OP04.md) · [API 05 · Creative production](../api/OP05.md) · [API 06 · Distribution](../api/OP06.md) · [API 10 · Operations and exit](../api/OP10.md) · [Database schema guide](README.md)
