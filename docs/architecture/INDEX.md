# Technical design entry point

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Start with an observable effect
Use [HLD · context, trust zones and deployment](TOPOLOGY.md) for boundaries, [LLD · execution sequences](SEQUENCES.md) for timing, [Low-level design](LLD.md) for module ownership, [Database schema guide](../database/README.md) for persistent constraints and [API conventions and transport bindings](../api/README.md) for wire semantics. [Case to API and research index](../TRACEABILITY.md) connects human scenarios, research questions, interface operations and storage. These are design artifacts only. No endpoint, schema migration, service deployment or provider integration exists.

## Review one path in both directions
Follow U062 from [07 · Financial operations](../phases/P07.md) through the refund example in [API exchanges and negative tests](../api/EXCHANGES.md). Locate enqueueAction, the reservation algorithm in [Transaction boundaries and race tests](../database/TRANSACTIONS.md) and the records in [Finance · 15 tables](../database/FINANCE.md). In reverse, inspect which operations reference refunds in [Finance · 15 tables](../database/FINANCE.md). Follow the concurrency hypothesis in [R20 · Concurrency](../research/R20.md). Its proposed test cannot be treated as evidence of successful execution.

## Design freeze
Before implementation, get independent review of authorization, transaction invariants, supported provider capabilities and data lifecycle. Resolve [Contract readiness and unresolved surfaces](../api/GAPS.md) per operation. Status applies independently to each interface, even where the business case has been documented.

## Sprint 00 review
[Sprint 00 · decision record](../sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](../sprints/D0-GAPS.md) · [Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Research review · what changed and what remains](../research/D0-REVIEW.md)

## Companion files
[Open system and data maps](../database/Maps.html)

## Referenced from
