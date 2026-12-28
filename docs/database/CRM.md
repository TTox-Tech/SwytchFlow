# CRM · 25 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Acquisition and customer relationships](../CRM.md).

## field_sets

Activate only after validating existing values.

- Fields · entity_kind text · edition count · state text · impact_digest digest

- Unique (workspace_id, entity_kind, edition)

- Operation touchpoints · proposeLayout [API 00 · Portable workspace](../api/OP00.md)

## fields

Validate type before saving and filter before reading.

- Fields · set_id id → field_sets · key text · kind text · visibility text · required_stage text?

- Unique (workspace_id, set_id, key)

- Operation touchpoints · proposeLayout [API 00 · Portable workspace](../api/OP00.md)

## field_values

Do not use optional fields as authority.

- Fields · field_id id → fields · subject protected reference · value structured · source_id id? → sources

- Unique (workspace_id, field_id, subject)

- Operation touchpoints · Internal or derived state. See [Low-level design](../architecture/LLD.md).

## saved_views

Validate allowed filter fields against the current role.

- Fields · owner_id id → principals · entity_kind text · filter structured · visibility text

- Index (workspace_id, owner_id, entity_kind)

- Operation touchpoints · previewBatch [API 01 · Offline engagement](../api/OP01.md), previewSegment [API 03 · Client acquisition](../api/OP03.md)

## batch_reviews

A preview is not blanket authority.

- Fields · view_id id → saved_views · action text · digest digest · expires_at instant

- Index (workspace_id, view_id, expires_at)

- Operation touchpoints · previewBatch [API 01 · Offline engagement](../api/OP01.md)

## batch_members

Block changed rows and never add new matches.

- Fields · batch_id id → batch_reviews · subject protected reference · expected_revision count · result text

- Unique (workspace_id, batch_id, subject)

- Operation touchpoints · previewBatch [API 01 · Offline engagement](../api/OP01.md)

## timeline_links

Read through the underlying object permission.

- Fields · party_id id → parties · event_id id → events · sensitivity text

- Unique (workspace_id, party_id, event_id)

- Operation touchpoints · getTimeline [API 01 · Offline engagement](../api/OP01.md)

## aliases

Canonical identity links are reversible and acyclic.

- Fields · primary_id id → parties · other_id id → parties · state text · evidence_id id → sources

- Unique (workspace_id, primary_id, other_id)

- Operation touchpoints · linkAlias [API 01 · Offline engagement](../api/OP01.md)

## assignment_history

Revalidate assignment on role changes.

- Fields · opportunity_id id → opportunities · owner_id id → principals · reason text · effective_at instant

- Index (workspace_id, opportunity_id, effective_at)

- Operation touchpoints · assignLead [API 03 · Client acquisition](../api/OP03.md)

## qualifications

No implicit consent from qualification.

- Fields · opportunity_id id → opportunities · evidence structured · readiness text · reason text

- Index (workspace_id, opportunity_id, created_at)

- Operation touchpoints · qualifyLead [API 01 · Offline engagement](../api/OP01.md)

## pipelines

Versioned definition with stage mapping.

- Fields · key text · edition count · label text · state text

- Unique (workspace_id, key, edition)

- Operation touchpoints · publishPipeline [API 03 · Client acquisition](../api/OP03.md)

## stages

Won and lost must remain distinguishable.

- Fields · pipeline_id id → pipelines · key text · position count · terminal text?

- Unique (workspace_id, pipeline_id, key) · Unique (workspace_id, pipeline_id, position)

- Operation touchpoints · publishPipeline [API 03 · Client acquisition](../api/OP03.md), transitionDeal [API 03 · Client acquisition](../api/OP03.md), readDeal [API 03 · Client acquisition](../api/OP03.md)

## transition_rules

Both endpoints belong to one edition.

- Fields · pipeline_id id → pipelines · from_id id → stages · to_id id → stages · condition structured

- Unique (workspace_id, pipeline_id, from_id, to_id)

- Operation touchpoints · publishPipeline [API 03 · Client acquisition](../api/OP03.md), transitionDeal [API 03 · Client acquisition](../api/OP03.md)

## deals

Amount and currency either present together or both absent.

- Fields · party_id id → parties · stage_id id → stages · owner_id id → principals · amount minor? · currency currency? · expected_close instant? · next_at instant?

- Index (workspace_id, owner_id, stage_id, next_at)

- Operation touchpoints · convertLead [API 03 · Client acquisition](../api/OP03.md), transitionDeal [API 03 · Client acquisition](../api/OP03.md), readDeal [API 03 · Client acquisition](../api/OP03.md)

## conversions

A retry resolves the original conversion.

- Fields · opportunity_id id → opportunities · deal_id id → deals · evidence structured

- Unique (workspace_id, opportunity_id) · Unique (workspace_id, deal_id)

- Operation touchpoints · convertLead [API 03 · Client acquisition](../api/OP03.md)

## deal_transitions

Append stage history and current projection atomically.

- Fields · deal_id id → deals · from_id id → stages · to_id id → stages · actor_id id → principals · reason text · evidence structured · command_id id → commands

- Unique (workspace_id, command_id) · Index (workspace_id, deal_id, created_at)

- Operation touchpoints · transitionDeal [API 03 · Client acquisition](../api/OP03.md)

## deal_projects

Attach accepted work once without replacing sales history.

- Fields · deal_id id → deals · project_id id → projects · agreement_id id → agreements

- Unique (workspace_id, deal_id, agreement_id) · Unique (workspace_id, project_id)

- Operation touchpoints · Internal or derived state. See [Low-level design](../architecture/LLD.md).

## audiences

Reviewed snapshot and dynamic view are separate.

- Fields · view_id id → saved_views · brand_id id → brands · channel text · purpose text · digest digest · expires_at instant

- Index (workspace_id, brand_id, expires_at)

- Operation touchpoints · previewSegment [API 03 · Client acquisition](../api/OP03.md), planSequence [API 03 · Client acquisition](../api/OP03.md), draftCampaign [API 03 · Client acquisition](../api/OP03.md)

## audience_members

Validate destination and purpose at dispatch.

- Fields · audience_id id → audiences · party_id id → parties · contact_id id → contacts · consent_id id? → consents · status text

- Unique (workspace_id, audience_id, party_id, contact_id)

- Operation touchpoints · previewSegment [API 03 · Client acquisition](../api/OP03.md)

## sequences

No new scheduled sends after a stop signal.

- Fields · audience_id id → audiences · stop_policy protected reference · zone text · max_attempts count · state text

- Index (workspace_id, audience_id, state)

- Operation touchpoints · planSequence [API 03 · Client acquisition](../api/OP03.md)

## sequence_steps

Human approval per recipient and external effect.

- Fields · sequence_id id → sequences · position count · draft_id id → draft_versions · delay_seconds count

- Unique (workspace_id, sequence_id, position)

- Operation touchpoints · planSequence [API 03 · Client acquisition](../api/OP03.md)

## campaigns

Drafting a campaign does not approve its spend.

- Fields · audience_id id → audiences · objective text · budget_id id → budgets · state text

- Index (workspace_id, audience_id, state)

- Operation touchpoints · draftCampaign [API 03 · Client acquisition](../api/OP03.md)

## campaign_members

Report only evidenced outcomes.

- Fields · campaign_id id → campaigns · member_id id → audience_members · variant protected reference · operation_id id? → operations

- Unique (workspace_id, campaign_id, member_id, variant)

- Operation touchpoints · Internal or derived state. See [Low-level design](../architecture/LLD.md).

## automation_rules

Only local allowed actions or review proposals.

- Fields · key text · edition count · trigger text · condition structured · action text · state text

- Unique (workspace_id, key, edition)

- Operation touchpoints · previewRule [API 04 · People and delivery](../api/OP04.md)

## rule_runs

One run per rule edition per source event.

- Fields · rule_id id → automation_rules · event_id id → events · outcome text · depth count

- Unique (workspace_id, rule_id, event_id)

- Operation touchpoints · previewRule [API 04 · People and delivery](../api/OP04.md)

## Referenced from
[Customer management from inquiry to renewal](../crm/DESIGN.md) · [API 00 · Portable workspace](../api/OP00.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 03 · Client acquisition](../api/OP03.md) · [API 04 · People and delivery](../api/OP04.md)
