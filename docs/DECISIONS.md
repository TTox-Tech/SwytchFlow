# Decision log

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

All decisions below are working proposals. Record a superseding entry with new evidence before changing a decision. Effective behaviour belongs in the linked owner page.

- D01 · Preserve migration as an independent product. Existing approval and verification semantics are specific to moves. Reassess shared libraries after proving two compatible consumers. [High-level design](architecture/HLD.md)
- D02 · Start offline with an editor. An entire engagement exposes coordination and collection failures before connector spending. Reassess after field observation. [Discovery and pilot design](DISCOVERY.md)
- D03 · Keep manual operation independent of models. Require the same validation for both modes to improve recovery and comparability. [Interface contracts](API.md)
- D04 · One writer per workspace avoids concurrent external effects during partitions. Consider richer collaboration only for drafts with measured conflict rates. [Optional hosting and deployment](DEPLOY-VM.md)
- D05 · Direct supplier billing preserves transparent costs. Validate that users can identify and cap every chargeable operation. [Cost and quota control](COSTS.md)
- D06 · Prefer existing editors and export formats until evidence shows a specific unmet editing task. [Creative production and rights](MEDIA.md)
- D07 · Introduce profession-specific modules only when common records fail an observed job. [End-to-end journeys](JOURNEYS.md)

## Referenced from
[Documentation ownership and change control](DOCS.md) · [Product requirements document](PRD.md) · [Discovery and pilot design](DISCOVERY.md) · [Change and review process](../CONTRIBUTING.md)
