# Research review · what changed and what remains

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Historical screening baseline before individual readings
The previous 17 passage notes were retained. The remaining 280 local PDFs were checked against their recorded SHA-256 digests and processed across all 6,015 extracted pages. A heuristic inspected 185,448 sentence-like segments for possible results, methods and caveats. That count includes noise, captions, references and fragments. A short candidate passage from each paper was screened. Forty-four of the 280 have additional source-specific notes. The other 236 are not used as evidence for a decision. Two earlier exclusions remain.

There are now 61 page-linked observations and 15 design interpretations. Zero papers are claimed as completely appraised. No reviewed passage is proof that the business application works. Method and limitation locators may refer to prior work. Extraction cannot establish diagram, statistical or appendix accuracy. Read the original version before citing any result externally. [Research mapping and appraisal protocol](README.md) defines full appraisal.

## Resolving apparently conflicting evidence
- S007 and S008 · an explanation may improve comfort while impairing appropriate reliance. Different tasks and measures prevent a direct contradiction. Hold the draft constant, vary explanation style, score mistaken approvals separately and prefer the safer condition. See [X01 · Review without false confidence](design/X01.md).
- S066 and S095 · more history can interfere with tool use while valid evidence is still necessary. Keep authoritative facts in scoped storage and compare bounded retrieval against full-context baselines. See [X02 · Evidence before recall](design/X02.md).
- S046 and S053 · a fluent response can coexist with unsafe speaker attribution. Identity and authorization checks remain mandatory even when latency improves. See [X05 · Voice under uncertainty](design/X05.md).
- S142 and S204 · replay identity helps when a response is lost. It cannot prove a third-party effect did not happen. Unknown operations require reconciliation. See [X10 · Phase-aware recovery](design/X10.md).
- S184 and S190 · different anomaly rates cannot decide whether a refund is legitimate. Use a human review queue and deterministic capacity checks. See [X13 · Review flags and drift](design/X13.md).

## Trace conventions
R numbers are the older topic-level routes. X numbers below are selected design interpretations with explicit supporting pages. A group source may support just one aspect of a design. The PRD, architecture and test implications are engineering decisions. They must not be attributed verbatim to individual studies. A sprint without an X entry may be justified by domain, product or safety requirements. It carries no implied research clearance.

## Outstanding reading work
For each version check sample and population, task definition, comparisons, baseline fairness, outcomes, effect sizes, limitations, conflicts, figures and appendices. Record transfer class and uncertainty. Revisit evidence grades after individual reading. No automated keyword or title match may elevate a paper to fully appraised.

## Other review pages
[Sprint 00 · decision record](../sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](../sprints/D0-GAPS.md) · [Paper rehearsal · synthetic Studio A](../sprints/PAPER-REHEARSAL.md) · [Two routes through the same decision](../sprints/REVIEW-FLOWS.md) · [Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Change and review process](../../CONTRIBUTING.md)

## Companion files
[Design interpretation matrix](decision-map.csv) · [All 299 study records](paper-map.csv)

## Referenced from
[Sprint 00 · decision record](../sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](../sprints/D0-GAPS.md) · [Paper rehearsal · synthetic Studio A](../sprints/PAPER-REHEARSAL.md) · [Two routes through the same decision](../sprints/REVIEW-FLOWS.md) · [Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Change and review process](../../CONTRIBUTING.md) · [X01 · Review without false confidence](design/X01.md) · [X02 · Evidence before recall](design/X02.md) · [X03 · Creative agency](design/X03.md) · [X04 · Work that disappears from metrics](design/X04.md) · [X05 · Voice under uncertainty](design/X05.md) · [X06 · Authority across turns](design/X06.md) · [X07 · Money from imperfect documents](design/X07.md) · [X08 · Editing and correction history](design/X08.md) · [X09 · Attribution discipline](design/X09.md) · [X10 · Phase-aware recovery](design/X10.md) · [X11 · Conflict boundaries](design/X11.md) · [X12 · Measure before optimizing](design/X12.md) · [X13 · Review flags and drift](design/X13.md) · [X14 · Informed delegation](design/X14.md) · [X15 · Visible adoption cost](design/X15.md) · [SwytchFlow](../../README.md) · [Product requirements document](../PRD.md) · [Sprint-wise development plan](../SPRINTS.md) · [Primary sprint for every case](../sprints/BACKLOG.md) · [Change and review process](../../CONTRIBUTING.md) · [Section 10 verification crosswalk](../VERIFICATION.md) · [Sprint 00 · planning review only](../sprints/SP00.md) · [Open questions and release blockers](../GAPS.md) · [Evidence and transfer limits](../RESEARCH.md) · [Delivery plan and build status](../PLAN.md) · [High-level design](../architecture/HLD.md) · [Low-level design](../architecture/LLD.md) · [Interface contracts](../API.md) · [Change and review process](../../CONTRIBUTING.md) · [Technical design entry point](../architecture/INDEX.md) · [Contract readiness and unresolved surfaces](../api/GAPS.md) · [Case to API and research index](../TRACEABILITY.md) · [Research mapping and appraisal protocol](README.md)
