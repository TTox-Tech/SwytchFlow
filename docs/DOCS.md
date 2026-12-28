# Documentation ownership and change control

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## One authoritative location
- Product scope lives in [Product charter](PRODUCT.md). Outcomes live in [Outcome roadmap](ROADMAP.md). Delivery order and batch state live in [Delivery plan and build status](PLAN.md). Verified facts live in [Current state](STATE.md).
- Scenario definitions live once in the phase registers linked from [Delivery plan and build status](PLAN.md). A reference uses its U number. Test evidence links back to that number. [Verification strategy](TESTING.md) defines how evidence is classified.
- [Data dictionary and persistence](DATA-MODEL.md) owns record semantics. [Transition catalogue](WORKFLOW.md) owns legal transitions. [Interface contracts](API.md) owns interface behaviour. [Recovery and error catalogue](ERRORS.md) owns recovery messages.
- [Approval contract](APPROVALS.md) owns authority over specific actions. [Access matrix](PERMISSIONS.md) owns access. [Data and communication lifecycle](PRIVACY.md) owns information handling. [Threat model and safety case](THREAT-MODEL.md) owns the abuse analysis.
- [Decision log](DECISIONS.md) records reasons and alternatives. [Open questions and release blockers](GAPS.md) records uncertainty. [Defect history and lessons](FIXES.md) records observed failures. A policy change belongs at its source, followed by affected links and tests.

## Update sequence
Locate the owner, find incoming references, edit that page, append the decision or correction, update affected proof and evidence state, then validate relative links and identifiers. Retain superseded material with its effective interval and replacement link. A new requirement gets a new identifier. Never reuse retired identifiers.

## Publication boundaries
Private research, enterprise screenshots, machine details and original drafts stay outside the shareable handbook. Preserve originals unchanged. A private archive may be cited by an internal inventory without exposing its contents. A public release requires a separate rights and privacy review. [SwytchDrive reference coverage](COVERAGE.md) records conceptual mapping rather than copying historic implementation claims.

## Technical references
[Technical design entry point](architecture/INDEX.md) · [Research mapping and appraisal protocol](research/README.md)

## Delivery references
[Product requirements document](PRD.md) owns release intent, [Sprint-wise development plan](SPRINTS.md) owns allocation and [Change and review process](../CONTRIBUTING.md) owns commit and signing procedure.

## Referenced from
