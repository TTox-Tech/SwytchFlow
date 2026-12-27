# Threat model and safety case

**SP01 implementation** · [Runtime and tables](architecture/RUNTIME.md) · [Local operations](DESKTOP.md) · [Evidence](STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Assets and trust boundaries
Protect client confidentiality, original media, financial integrity, authorization receipts, credentials and continuity of work. Treat inbound text, files, model output, callbacks and third-party status as untrusted. Distinguish desktop, worker, hosted tenant, external actor and provider boundaries.

## Risk to control to proof
- Impersonation · bind actor and resource to a verified context. Test shared phones and forwarded client links. [Access matrix](PERMISSIONS.md)
- Tampering · bind approval to immutable content and policy. Change one destination or amount after approval and require rejection. [Approval contract](APPROVALS.md)
- Repudiation · retain redacted evidence and verified history. Reconcile an interrupted audit entry after restore. [Reliability, incidents and business exit](RECOVERY.md)
- Disclosure · restrict retrieval before ranking, including caches and exports. Compare two workspaces with similar names. [Data and communication lifecycle](PRIVACY.md)
- Resource exhaustion · bound file sizes, processing time, concurrency and spend. Exercise oversized input and quota exhaustion. [Files and object storage](OBJECT-STORAGE.md)
- Excess authority · separate draft tools from execution and recompute effects at runtime. Test a hostile instruction spread across messages. [Agent conformance suite](AGENTS-CONFORMANCE.md)
- Economic loss · duplicate events and unknown receipts cannot repeat transfers. Exercise the reservation race in [Money, documents and reconciliation](FINANCE.md).

## Review checklist
Identify new trust boundary, sensitive fields, actor, worst irreversible outcome, fail-closed behaviour, detection, escalation owner and residual risk. Require negative tests and an independent reviewer for changed authority. No risk is closed by prose alone.

Research question · [R09 · Prompt injection](research/R09.md)

## Referenced from
