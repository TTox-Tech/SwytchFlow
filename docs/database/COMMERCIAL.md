# Commercial · 17 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Acquisition and customer relationships](../CRM.md).

## opportunities

Record lost and declined explicitly.

- Fields · party_id id → parties · source_id id → sources · owner_id id → principals · status text · next_at instant?

- Index (workspace_id, owner_id, status, next_at)

- Operation touchpoints · createOpportunity [API 01 · Offline engagement](../api/OP01.md), assignLead [API 03 · Client acquisition](../api/OP03.md), qualifyLead [API 01 · Offline engagement](../api/OP01.md), convertLead [API 03 · Client acquisition](../api/OP03.md)

## projects

No party needed for personal work.

- Fields · brand_id id → brands · party_id id? → parties · opportunity_id id? → opportunities · name text · zone text · status text · owner_id id → principals

- Index (workspace_id, status, updated_at)

- Operation touchpoints · createProject [API 01 · Offline engagement](../api/OP01.md), getProject [API 01 · Offline engagement](../api/OP01.md), closeProject [API 01 · Offline engagement](../api/OP01.md), listProjects [API 01 · Offline engagement](../api/OP01.md)

## project_parties

Separate buyer, billing recipient and creative reviewer.

- Fields · project_id id → projects · party_id id → parties · duty text

- Unique (workspace_id, project_id, party_id, duty)

- Operation touchpoints · createProject [API 01 · Offline engagement](../api/OP01.md)

## quotes

Freeze all fields and lines on issue.

- Fields · project_id id → projects · party_id id → parties · edition count · currency currency · deposit minor · total minor · expires_at instant · digest digest · state text

- Unique (workspace_id, project_id, edition)

- Operation touchpoints · draftQuote [API 01 · Offline engagement](../api/OP01.md), recordAcceptance [API 01 · Offline engagement](../api/OP01.md), draftChange [API 04 · People and delivery](../api/OP04.md), issueQuote [API 01 · Offline engagement](../api/OP01.md), getQuote [API 01 · Offline engagement](../api/OP01.md)

## quote_lines

Currency inherited from quote, quantity positive.

- Fields · quote_id id → quotes · position count · rate_id id? → rate_versions · label text · quantity count · unit_price minor · line_total minor

- Unique (workspace_id, quote_id, position)

- Operation touchpoints · draftQuote [API 01 · Offline engagement](../api/OP01.md), draftChange [API 04 · People and delivery](../api/OP04.md), getQuote [API 01 · Offline engagement](../api/OP01.md)

## agreements

Only current issued edition accepted.

- Fields · project_id id → projects · quote_id id → quotes · accepted_by id → parties · evidence_id id → sources · accepted_at instant · digest digest

- Unique (workspace_id, quote_id)

- Operation touchpoints · recordAcceptance [API 01 · Offline engagement](../api/OP01.md), recordCollection [API 01 · Offline engagement](../api/OP01.md), approveChange [API 04 · People and delivery](../api/OP04.md), getBalance [API 01 · Offline engagement](../api/OP01.md)

## changes

Accepted amendment must belong to same project.

- Fields · agreement_id id → agreements · replacement_quote_id id → quotes · reason text · due_at instant · state text · evidence_id id? → sources

- Unique (workspace_id, replacement_quote_id)

- Operation touchpoints · draftChange [API 04 · People and delivery](../api/OP04.md), approveChange [API 04 · People and delivery](../api/OP04.md)

## series

Version changes affect future occurrences only.

- Fields · agreement_id id → agreements · zone text · rule text · month_end text · rollover count · effective_at instant

- Index (workspace_id, agreement_id, effective_at)

- Operation touchpoints · createSeries [API 04 · People and delivery](../api/OP04.md)

## occurrences

Period close cannot double carry.

- Fields · series_id id → series · local_key text · due_at instant · status text

- Unique (workspace_id, series_id, local_key)

- Operation touchpoints · createSeries [API 04 · People and delivery](../api/OP04.md)

## commitments

Preserve prior promise through history.

- Fields · project_id id → projects · owner_id id → principals · source_id id → sources · due_at instant · status text · occurrence_id id? → occurrences

- Index (workspace_id, owner_id, status, due_at)

- Operation touchpoints · getProject [API 01 · Offline engagement](../api/OP01.md), createPromise [API 01 · Offline engagement](../api/OP01.md)

## dependencies

No self or transitive cycle.

- Fields · successor_id id → commitments · predecessor_id id → commitments

- Unique (workspace_id, successor_id, predecessor_id)

- Operation touchpoints · createPromise [API 01 · Offline engagement](../api/OP01.md)

## tasks

Reassign on departure.

- Fields · commitment_id id → commitments · assignee_id id → principals · state text · due_at instant

- Index (workspace_id, assignee_id, state, due_at)

- Operation touchpoints · createPromise [API 01 · Offline engagement](../api/OP01.md)

## time_entries

Positive duration and reviewed overlaps.

- Fields · task_id id → tasks · worker_id id → principals · start_at instant · end_at instant · approved_by id? → principals

- Index (workspace_id, worker_id, start_at)

- Operation touchpoints · logTime [API 04 · People and delivery](../api/OP04.md)

## resources

Bookable canonical resource.

- Fields · label text · capacity count · zone text

- Index (workspace_id, label)

- Operation touchpoints · holdSlot [API 01 · Offline engagement](../api/OP01.md)

## reservations

Half-open allocation only under capacity.

- Fields · resource_id id → resources · project_id id? → projects · start_at instant · end_at instant · expires_at instant · status text

- Index (workspace_id, resource_id, start_at, end_at)

- Operation touchpoints · holdSlot [API 01 · Offline engagement](../api/OP01.md)

## threads

Never join histories by phone number.

- Fields · party_id id → parties · project_id id? → projects · channel text · account_id id? → connections

- Index (workspace_id, party_id, channel)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md)

## messages

Incoming reply invalidates pending follow-up.

- Fields · thread_id id → threads · source_id id → sources · direction text · received_at instant · operation_id id? → operations

- Index (workspace_id, thread_id, received_at)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md)

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 03 · Client acquisition](../api/OP03.md) · [API 04 · People and delivery](../api/OP04.md) · [Database schema guide](README.md)
