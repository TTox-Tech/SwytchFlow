# Money, documents and reconciliation

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Separate records
An agreement defines value. An invoice requests payment. A capture records collection. A settlement moves processor balances to the merchant. Fees, credit notes, disputes and refunds have distinct references. Display agreed value remaining separately from issued receivables. A payment screenshot alone cannot establish processor confirmation.

## Calculation rules
Use checked integer minor units, an explicit currency scale and a documented rounding convention. Preserve amount, currency, original rate source and time for exchange. Never automatically allocate across currencies. Store overpayments as unapplied credit until reviewed. Each journal entry balances independently per currency. An issued invoice keeps its original number, parties, lines, dates, tax basis and attachments. A correction references the original.

## Worked settlement
An illustrative ₹10,000 issued invoice receives ₹6,000. Allocate ₹6,000 and show ₹4,000 due. If a processor settles ₹5,850 after a ₹150 fee, reconcile cash ₹5,850 plus fee ₹150 against ₹6,000 captured. The customer still owes ₹4,000. Processor costs are never added to the customer's balance by inference.

## Refunds and disputes
Compute capacity on one original capture after confirmed refunds, pending reservations and applicable holds. A ₹6,000 capture with ₹1,000 refunded and ₹2,000 pending allows ₹3,000 more if unrestricted. Two concurrent ₹2,000 requests must not both succeed. Hold the reservation on uncertain outcomes. Require the owner's exact approval of amount, reason and original instrument. A dispute suspends automation while evidence is reconciled. Issue a credit separately if the underlying price changes.

## Expenses and period close
Split personal, reimbursable and project expense amounts with source evidence. Record supplier commitments separately from paid expenses. Compare invoices, captures, allocations, processor statement, bank receipts, cash entries, fees, credits and disputes at close. Resolve exceptions or carry them forward visibly with an owner. Post later corrections in an authorized adjustment period. Provide restricted accountant exports and reconciliation totals.

These are proposed product invariants. Jurisdiction-specific invoice numbering, tax, credit and retention behaviour require professional validation before issue. [07 · Financial operations](phases/P07.md) and [Open questions and release blockers](GAPS.md) define release gates.

Research question · [R20 · Concurrency](research/R20.md)

Research question · [R25 · Payment anomalies](research/R25.md)

## Referenced from
[End-to-end journeys](JOURNEYS.md) · [Paper rehearsal for a paid project](WALKTHROUGH.md) · [01 · Offline engagement](phases/P01.md) · [07 · Financial operations](phases/P07.md) · [Cross-module impact register](BOUNDARIES.md) · [Orders, supplier work and returns](COMMERCE.md) · [Data dictionary and persistence](DATA-MODEL.md) · [Transition catalogue](WORKFLOW.md) · [Threat model and safety case](THREAT-MODEL.md) · [Finance · 15 tables](database/FINANCE.md) · [Case to API and research index](TRACEABILITY.md) · [R20 · Concurrency](research/R20.md) · [R25 · Payment anomalies](research/R25.md)
