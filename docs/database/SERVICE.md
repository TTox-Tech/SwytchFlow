# Service · 15 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Service delivery, renewals and support](../SERVICE.md).

## calls

Minimal record without audio by default.

- Fields · party_id id? → parties · purpose text · language text · consent_id id? → consents · state text · started_at instant?

- Index (workspace_id, state, created_at)

- Operation touchpoints · startIntake [API 08 · Calls and reception](../api/OP08.md)

## recaps

No contractual promise from model output.

- Fields · call_id id → calls · edition count · evidence_id id → sources · confirmed structured · uncertain structured

- Unique (workspace_id, call_id, edition)

- Operation touchpoints · saveRecap [API 08 · Calls and reception](../api/OP08.md)

## cases

Case links to historic terms.

- Fields · party_id id → parties · subject protected reference · policy_version text · severity text · due_at instant · owner_id id → principals · state text

- Index (workspace_id, owner_id, state, due_at)

- Operation touchpoints · createCase [API 06 · Distribution](../api/OP06.md), prepareRemedy [API 09 · Additional professions](../api/OP09.md)

## remedies

Separate owner authority for money.

- Fields · case_id id → cases · kind text · operation_id id? → operations · approval_id id? → decisions

- Index (workspace_id, case_id, created_at)

- Operation touchpoints · createCase [API 06 · Distribution](../api/OP06.md), prepareRemedy [API 09 · Additional professions](../api/OP09.md)

## skus

No mixing quantities across unit types.

- Fields · brand_id id → brands · code text · unit text

- Unique (workspace_id, brand_id, code)

- Operation touchpoints · reserveStock [API 09 · Additional professions](../api/OP09.md)

## stock

Reserved and quarantined together cannot exceed physical units.

- Fields · location_id id → locations · sku_id id → skus · on_hand count · reserved count · quarantined count

- Unique (workspace_id, location_id, sku_id)

- Operation touchpoints · reserveStock [API 09 · Additional professions](../api/OP09.md), fulfilOrder [API 09 · Additional professions](../api/OP09.md), receiveReturn [API 09 · Additional professions](../api/OP09.md)

## stock_moves

Append movements and update projection together.

- Fields · stock_id id → stock · command_id id → commands · kind text · quantity count

- Unique (workspace_id, stock_id, command_id, kind)

- Operation touchpoints · fulfilOrder [API 09 · Additional professions](../api/OP09.md), receiveReturn [API 09 · Additional professions](../api/OP09.md)

## orders

Aggregate partial line status.

- Fields · party_id id → parties · location_id id → locations · state text

- Index (workspace_id, party_id, state)

- Operation touchpoints · reserveStock [API 09 · Additional professions](../api/OP09.md)

## order_lines

Only positive quantities.

- Fields · order_id id → orders · sku_id id → skus · position count · quantity count

- Unique (workspace_id, order_id, position)

- Operation touchpoints · reserveStock [API 09 · Additional professions](../api/OP09.md)

## holds

Lock eligible stock before holding.

- Fields · line_id id → order_lines · stock_id id → stock · quantity count · expires_at instant · state text

- Index (workspace_id, stock_id, state, expires_at)

- Operation touchpoints · reserveStock [API 09 · Additional professions](../api/OP09.md)

## shipments

Cannot exceed residual held quantity.

- Fields · hold_id id → holds · quantity count · evidence_id id → sources · command_id id → commands

- Unique (workspace_id, command_id)

- Operation touchpoints · fulfilOrder [API 09 · Additional professions](../api/OP09.md)

## returns

Incoming units start quarantined.

- Fields · shipment_id id → shipments · quantity count · evidence_id id → sources · condition text

- Index (workspace_id, shipment_id, created_at)

- Operation touchpoints · receiveReturn [API 09 · Additional professions](../api/OP09.md)

## purchases

No financial transfer on creation.

- Fields · supplier_id id → parties · due_at instant · currency currency · state text

- Index (workspace_id, supplier_id, state)

- Operation touchpoints · createPurchase [API 07 · Financial operations](../api/OP07.md)

## purchase_lines

Reconcile promised quantity to received.

- Fields · purchase_id id → purchases · position count · sku_id id → skus · quantity count · price minor

- Unique (workspace_id, purchase_id, position)

- Operation touchpoints · createPurchase [API 07 · Financial operations](../api/OP07.md)

## receipts_goods

Inspect before stock becomes available.

- Fields · line_id id → purchase_lines · quantity count · evidence_id id → sources

- Index (workspace_id, line_id, created_at)

- Operation touchpoints · Internal or derived state. See [Low-level design](../architecture/LLD.md).

## Referenced from
[API 06 · Distribution](../api/OP06.md) · [API 07 · Financial operations](../api/OP07.md) · [API 08 · Calls and reception](../api/OP08.md) · [API 09 · Additional professions](../api/OP09.md) · [Database schema guide](README.md)
