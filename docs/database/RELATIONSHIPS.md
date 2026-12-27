# Entity relationships and aggregate boundaries

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

Read 1 to N as one parent with zero or more children. A join record carries business meaning. The table dictionaries own exact fields. Scope and composite key rules are in [Database schema guide](README.md).

## Commercial relationships
- Parties N to N contacts through party_contacts. Projects N to N parties through project_parties. Billing recipient and reviewer may differ.
- Projects 1 to N quotes. Each quote owns line positions. A quote has zero or one agreement. Agreements have many proposed changes. An accepted change points to a replacement quote belonging to the original project.
- Commitments 1 to N tasks. Dependencies form a directed acyclic graph inside one project. A series owns occurrences. An occurrence can give rise to several commitments.
- Sources 1 to N observations. An observation may support a confirmed fact. A semantic key has many effective versions and at most one open interval.

## Financial relationships
- Agreement 1 to N invoices. Each issued invoice may have many credit records. Payments N to N invoices through allocations. A single capture can have several refunds and disputes. Settlement items associate captures with processor payouts.
- Period 1 to N journal entries. Entry 1 to N postings, at least two when posted. A reversal links a prior entry in the same workspace. Balancing is checked per currency.
- Order 1 to N order lines. A hold references a line and one stock bucket. Shipments consume holds. Returns reference shipment quantity. A physical return does not grant an automatic financial action.

## Execution relationships
A proposal has one terminal decision at most. A positive decision can fund at most one governed operation. A command owns at most one job in this design. Multi-destination work uses separate child commands and approvals. Each operation has many attempts, evidence receipts and spend holds by budget. Jobs are mutable execution projections. A durable outbox item triggers work. Audit records point to committed events.

## Content
An object is scoped immutable content. Multiple assets or artifact versions can reference it. Timeline segments link version and asset. Review sessions refer to a single immutable version. Several comments may arrive on one review. A publication belongs to one version, account and operation.

## Companion files
[Open system and data maps](Maps.html)

## Referenced from
[Data dictionary and persistence](../DATA-MODEL.md) · [Database schema guide](README.md)
