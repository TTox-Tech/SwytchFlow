# Client review and team handoff

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Sharing
The owner chooses project, version, named reviewer, capability and expiry. Show the exact client view before issuing an invitation. A scoped invitation is exchanged for a limited session. Keep invitation secrets out of referrers, diagnostics and analytics. Financial access requires a separately authorized role.

## Review paths
A reviewer may comment, request changes or approve the presented version. The interface identifies who is authorized to accept. Preserve frame or timestamp, content digest and version with each comment. A newer revision invalidates pending approval without moving historical comments. Offer accessible text feedback and a low-bandwidth alternative.

## Delegation
List outstanding tasks, deadlines, dependencies, time entries and confidentiality level before reassigning. Require the receiving person to accept the transfer. On staff exit revoke access immediately, route unfinished work to the owner and review all pending actions attributable to that person. Handover cannot transfer an approval. [Access matrix](PERMISSIONS.md) controls scopes and [04 · People and delivery](phases/P04.md) verifies conflicts.

## Referenced from
[End-to-end journeys](JOURNEYS.md) · [04 · People and delivery](phases/P04.md) · [05 · Creative production](phases/P05.md) · [Access matrix](PERMISSIONS.md) · [Case to API and research index](TRACEABILITY.md)
