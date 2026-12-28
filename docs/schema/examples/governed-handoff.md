# Example B · governed handoff

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../../STATE.md). [Guide](../../START.md) · [Plan](../../PLAN.md)

A new request S8 references the reviewed Q1 bytes from [Example A · local quote](local-quote.md), named recipient contact C9 version 2, sender account A3, current policy and one approved operation. The owner reviews exact content and a spend limit. This example assumes a synthetic provider with a status lookup.

Inject a timeout after external acceptance. Display unknown. A later receipt matched to S8 confirms one effect. An identical replay must not send again. A changed recipient version requires a new proposal. If the status method is unavailable, require manual evidence. [Workflow specification v1](../workflow-spec.v1.md) defines the intended fields.

## Referenced from
[SwytchDrive reference coverage](../../COVERAGE.md) · [Workflow specification v1](../workflow-spec.v1.md) · [Example A · local quote](local-quote.md) · [Approval contract](../../APPROVALS.md)
