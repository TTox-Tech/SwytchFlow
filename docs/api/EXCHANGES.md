# API exchanges and negative tests

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Example 1 · local quote
A coordinator reads resource J17 at revision 3 and receives the strong validator "J17-v3". Submit draftQuote for J17 with that If-Match value, a new request key, party StudioA, three units at INR 400000 minor each and deposit INR 600000. Expected 201 with a new immutable quote reference and server total INR 1200000 in its stored lines and summary. The generic response is a handle. getQuote now returns typed line and total details. The rendering contract remains open.

Replaying the same intent must return the same quote ID. Reusing that key for four units must give 409. A new key with an obsolete project validator must give 412. A deposit exceeding total fails semantic validation even if its JSON shape is valid.

## Example 2 · refund after an earlier partial refund
The proposal uses a scoped payment reference, exact amount INR 200000, case evidence and the reviewed original payment account. A fresh owner check is required at approval. The server recomputes the aggregate balance and checks a current validator for each transition. Human approval does not reserve funds until the transaction in [Transaction boundaries and race tests](../database/TRANSACTIONS.md) succeeds.

A successful enqueue returns 202 with a job ID. After a lost reply the operation reads unknown and the hold remains. Submit reconcileAction against the original operation and verify a single matching provider effect. An unrelated callback with the same amount must not be applied. Only an authoritative confirmation finalizes the refund.

## Example 3 · stale client review
A named reviewer may submit request_changes for artifact V2. Replaying the original request must not add a second comment. Accepting V2 after replacement with V3 requires returning a conflict for the superseded review, even if the actor still holds a valid session.

## Fixture limits
The linked JSON examples exercise schema shape. They do not grant credentials, execute a workflow, establish billing or demonstrate domain invariants. Negative fixtures must fail schema validation. Cross-row assertions belong in [Transaction boundaries and race tests](../database/TRANSACTIONS.md) and [Verification strategy](../TESTING.md).

## Referenced from
[Interface contracts](../API.md) · [Verification strategy](../TESTING.md) · [Technical design entry point](../architecture/INDEX.md) · [API conventions and transport bindings](README.md)
