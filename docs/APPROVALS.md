# Approval contract

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Decision surface
Show business identity, destination, intended effect, exact version, differences, timing, cost, reversibility and blocking evidence. Give Approve, Edit and Deny comparable access. An agreement signed by a client is evidence of terms. It cannot confer the owner's authority to send or refund.

## Binding
Bind the established approval digest to actor, workspace, policy version, recipient, provider account, normalized payload, attachments, rights, amount and currency, schedule, expiry and limits. A changed input makes the old card stale. Agent-originated requests expire within 24 hours. Scheduling beyond that interval requires new approval or an immediate approved scheduling action with a specific future instant.

## Authority classes
Local drafts remain editable. Sensitive exports require explicit scope review. External effects require a reviewed human decision. Refunds require separate confirmation and a fresh owner identity check. An agent cannot approve its own output. A revoked role, account or policy stops execution even after approval. Record denial without coercive re-prompting. See [Access matrix](PERMISSIONS.md) and [Example B · governed handoff](schema/examples/governed-handoff.md).

Research question · [R00 · Trust](research/R00.md)

## Referenced from
