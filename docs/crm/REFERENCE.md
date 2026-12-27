# SwytchDrive reference and adaptation

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

Compared 57da2a2 with 9350291. This is a design reference, not a dependency on migration code.
- [Navigation and saved steps](https://github.com/TTox-Tech/SwytchDrive/blob/93502912690cea7f9ed957cb50b748933136a020/app/ui/js/app.js#L43-L92) inform the proposed Console, Customers, Policies, Activity and Settings. Keep connected provider accounts under Settings, separate from customer companies. Earlier references to a wizard mean guided steps on the same draft.
- [Console behavior](https://github.com/TTox-Tech/SwytchDrive/blob/93502912690cea7f9ed957cb50b748933136a020/app/ui/js/screens/assistant.js#L297-L355) informs inline approvals and progress. Keep provider-specific detection outside the new UI. A terminal result wins over a late running notification.
- [Verification history](https://github.com/TTox-Tech/SwytchDrive/blob/93502912690cea7f9ed957cb50b748933136a020/docs/STATE.md) informs tests for exact approval, secret filtering, audit continuity and verified disconnect. Keep machine isolation and live provider verification open. A reference implementation cannot establish those guarantees for this product.
- Keep private operating instructions local. Publish shared contributor rules and reproducible CI checks separately. [Customer management from inquiry to renewal](DESIGN.md)

## Referenced from
[CRM workflows by mode](WORKFLOWS.md) · [Customer management from inquiry to renewal](DESIGN.md) · [Modules and features](../MODULES.md) · [Sprint 00 · decision record](../sprints/D0.md) · [SwytchFlow](../../README.md) · [Current state](../STATE.md) · [Product requirements document](../PRD.md) · [Sprint-wise development plan](../SPRINTS.md) · [Acquisition and customer relationships](../CRM.md) · [High-level design](../architecture/HLD.md) · [Low-level design](../architecture/LLD.md) · [Database schema guide](../database/README.md)
