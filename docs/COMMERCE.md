# Orders, supplier work and returns

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Quantities
Record SKU, variant, unit, location, on-hand, held, quarantined and inbound separately. Available stock equals eligible on-hand less active holds. Expected inbound stock appears in forecasts only. Check availability and reserve in one transaction. A cancelled local hold releases the reservation once.

## Purchase to fulfilment
Link supplier quote, purchase approval, ordered quantity, expected date, receipt and bill. Show quantity and price differences before recording payable status. Changed bank details require independent verification. No direct supplier transfer is implied. For split fulfilment keep one record per shipment and line with recipient, evidence and residual quantity.

## Return rehearsal
Start with five eligible units. Reserve three and ship two. Three remain physically on hand, one held and two available. One damaged unit comes back. Physical stock becomes four, with one quarantined and one held. Available stays two. Inspection alone cannot initiate a refund. See [Money, documents and reconciliation](FINANCE.md) and [09 · Additional professions](phases/P09.md).

## Referenced from
[End-to-end journeys](JOURNEYS.md) · [07 · Financial operations](phases/P07.md) · [09 · Additional professions](phases/P09.md) · [Data dictionary and persistence](DATA-MODEL.md) · [Case to API and research index](TRACEABILITY.md)
