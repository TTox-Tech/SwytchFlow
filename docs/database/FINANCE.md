# Finance · 15 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Money, documents and reconciliation](../FINANCE.md).

## invoice_series

Lock counter only at issue.

- Fields · brand_id id → brands · fiscal_period text · prefix text · next_number count

- Unique (workspace_id, brand_id, fiscal_period, prefix)

- Operation touchpoints · issueInvoice [API 07 · Financial operations](../api/OP07.md)

## invoices

Number and issue time assigned together.

- Fields · agreement_id id → agreements · series_id id? → invoice_series · number count? · issued_at instant? · due_at instant · currency currency · total minor · tax_profile protected reference · state text · digest digest

- Unique (workspace_id, series_id, number)

- Operation touchpoints · draftInvoice [API 07 · Financial operations](../api/OP07.md), issueInvoice [API 07 · Financial operations](../api/OP07.md), creditInvoice [API 07 · Financial operations](../api/OP07.md)

## invoice_lines

Integer currency from header and documented rounding.

- Fields · invoice_id id → invoices · position count · label text · quantity count · unit_price minor · tax minor · total minor

- Unique (workspace_id, invoice_id, position)

- Operation touchpoints · draftInvoice [API 07 · Financial operations](../api/OP07.md)

## credits

No automatic payment movement.

- Fields · invoice_id id → invoices · amount minor · reason text · evidence_id id → sources · approved_by id → principals

- Index (workspace_id, invoice_id, created_at)

- Operation touchpoints · creditInvoice [API 07 · Financial operations](../api/OP07.md)

## payments

Manual entries additionally use a scoped duplicate check.

- Fields · account_id id? → connections · party_id id → parties · agreement_id id? → agreements · reference protected reference · amount minor · currency currency · captured_at instant · evidence_id id → sources · grade text · state text

- Unique (workspace_id, account_id, reference)

- Operation touchpoints · recordCollection [API 01 · Offline engagement](../api/OP01.md), enqueueAction [API 03 · Client acquisition](../api/OP03.md), allocatePayment [API 07 · Financial operations](../api/OP07.md), openDispute [API 07 · Financial operations](../api/OP07.md), getBalance [API 01 · Offline engagement](../api/OP01.md), getRefundCapacity [API 07 · Financial operations](../api/OP07.md)

## allocations

No over-allocation or cross-currency posting.

- Fields · payment_id id → payments · invoice_id id → invoices · amount minor · command_id id → commands

- Unique (workspace_id, payment_id, invoice_id, command_id)

- Operation touchpoints · recordCollection [API 01 · Offline engagement](../api/OP01.md), allocatePayment [API 07 · Financial operations](../api/OP07.md), getBalance [API 01 · Offline engagement](../api/OP01.md)

## refunds

Unknown amounts remain reserved.

- Fields · payment_id id → payments · operation_id id → operations · amount minor · reason text · state text · approved_by id → principals

- Unique (workspace_id, operation_id) · Index (workspace_id, payment_id, state)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md), reconcileAction [API 03 · Client acquisition](../api/OP03.md), getRefundCapacity [API 07 · Financial operations](../api/OP07.md)

## disputes

Block automation pending reviewed outcome.

- Fields · payment_id id → payments · evidence_id id → sources · due_at instant · state text · hold_amount minor

- Index (workspace_id, payment_id, state)

- Operation touchpoints · openDispute [API 07 · Financial operations](../api/OP07.md), getRefundCapacity [API 07 · Financial operations](../api/OP07.md)

## settlements

Match statement and processor balance.

- Fields · account_id id → connections · reference protected reference · currency currency · net minor · fee minor · received_at instant

- Unique (workspace_id, account_id, reference)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md)

## settlement_items

Partial settlement lineage.

- Fields · settlement_id id → settlements · payment_id id → payments · amount minor

- Unique (workspace_id, settlement_id, payment_id)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md)

## periods

Prevent overlapping accounting periods.

- Fields · brand_id id → brands · start_at instant · end_at instant · state text · closed_by id? → principals

- Unique (workspace_id, brand_id, start_at)

- Operation touchpoints · closePeriod [API 07 · Financial operations](../api/OP07.md)

## journal_entries

No mutation after posting.

- Fields · period_id id → periods · command_id id → commands · purpose text · reversal_id id? → journal_entries · posted_at instant

- Unique (workspace_id, command_id, purpose)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md), allocatePayment [API 07 · Financial operations](../api/OP07.md), closePeriod [API 07 · Financial operations](../api/OP07.md)

## postings

Debits equal credits within each currency.

- Fields · entry_id id → journal_entries · position count · account text · currency currency · side text · amount minor

- Unique (workspace_id, entry_id, position)

- Operation touchpoints · reconcileAction [API 03 · Client acquisition](../api/OP03.md), allocatePayment [API 07 · Financial operations](../api/OP07.md), closePeriod [API 07 · Financial operations](../api/OP07.md)

## expenses

Costs and reimbursable charges remain distinct.

- Fields · project_id id? → projects · party_id id? → parties · amount minor · currency currency · category text · evidence_id id → sources

- Index (workspace_id, project_id, created_at)

- Operation touchpoints · recordExpense [API 07 · Financial operations](../api/OP07.md)

## statement_rows

Unmatched balance requires assigned exception.

- Fields · period_id id → periods · source_id id → sources · row_key text · amount minor · side text · currency currency · outcome text

- Unique (workspace_id, source_id, row_key)

- Operation touchpoints · closePeriod [API 07 · Financial operations](../api/OP07.md)

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Technical design entry point](../architecture/INDEX.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 03 · Client acquisition](../api/OP03.md) · [API 07 · Financial operations](../api/OP07.md) · [Database schema guide](README.md)
