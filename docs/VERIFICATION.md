# Section 10 verification crosswalk

**SP01 implementation** · [Runtime and tables](architecture/RUNTIME.md) · [Local operations](DESKTOP.md) · [Evidence](STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

This is the future verification plan. No implementation suite has run for this documentation edition. For work in SwytchDrive run the active section 10 list verbatim. For a separate product establish reviewed equivalents before code claims readiness. Do not report a missing suite as a pass or point a new app at the old application's test results.

## Required lanes
1. Fetch and verify the pinned Swytchcode CLI for the build target using the trusted hash. Record version, catalogue and policy fixture revisions.
2. Check Rust formatting and locked workspace Clippy with warnings denied. Run locked workspace tests.
3. Execute the core within_budget tests on one CPU with the large synthetic inventory. Track time and peak memory.
4. Build the locked CLI and run end-to-end scenarios on one CPU with fake providers.
5. Run migration safety in the reference product. Also require workflow safety, immutable originals, balances and duplicate-effect checks for the new product.
6. Run the agent red team and both conformance controls. The reference agent must pass and the intentionally unsafe fixture must fail for the expected reason.
7. Run the policy gate against origin/main, confirm changes are recorded and validate the installed pack with the pinned CLI.
8. Run Chromium desktop smoke. For UI changes attach screenshots, native WebKitGTK visual evidence and keyboard-only proof. Show screenshots to the maintainer before handoff.
9. Verify VM update and assistant installation scripts in isolated test fixtures. No installation on a maintainer machine.
10. Verify pinned actions, dependency, secret, vulnerability and image scans plus required hosted CI on the reviewed revision. Apply the threat checklist to each PR. [Build and supply-chain gates](DEVSECOPS.md) records the full security scope.

## Failure protocol
Run focused checks during work. After failures, rerun only the failures until fixed and then the full list once. Preserve diagnostics in sanitized form. Record exact commands used, revision, environment, counts, failed attempts and remaining uncertainty. No automated tests on real owner accounts. Live proof is a separate maintainer action. The PR remains blocked while mandatory evidence is absent.

## Sprint 00 review
[Sprint 00 · decision record](sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](sprints/D0-GAPS.md) · [Four critical traces and contract corrections](sprints/CONTRACT-REVIEW.md) · [Research review · what changed and what remains](research/D0-REVIEW.md)

## Referenced from
[Change and review process](../CONTRIBUTING.md) · [SP01 · Local workspace](sprints/SP01.md) · [SP02 · Import and recovery](sprints/SP02.md) · [SP03 · Rates and contacts](sprints/SP03.md) · [SP04 · Enquiry and availability](sprints/SP04.md) · [SP05 · Quote and acceptance](sprints/SP05.md) · [SP06 · Commitments and delivery](sprints/SP06.md) · [SP07 · Offline closeout](sprints/SP07.md) · [SP08 · Bilingual evidence intake](sprints/SP08.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · [SP11 · Permitted lead sourcing](sprints/SP11.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · [SP15 · Time, series and scope](sprints/SP15.md) · [SP16 · Client review and continuity](sprints/SP16.md) · [SP17 · Source to creative draft](sprints/SP17.md) · [SP18 · Review and final export](sprints/SP18.md) · [SP19 · Destination control](sprints/SP19.md) · [SP20 · Community and repurposing](sprints/SP20.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · [SP23 · Expenses and close](sprints/SP23.md) · [SP24 · Forecast and accountant handoff](sprints/SP24.md) · [SP25 · Voice notes and reception](sprints/SP25.md) · [SP26 · Live call handoff](sprints/SP26.md) · [SP27 · Support and renewal](sprints/SP27.md) · [SP28 · Shop operations](sprints/SP28.md) · [SP29 · Cross-profession validation](sprints/SP29.md) · [SP30 · Operational cost and reporting](sprints/SP30.md) · [SP31 · Incidents and disaster recovery](sprints/SP31.md) · [SP32 · Exit and public release](sprints/SP32.md) · [Verification strategy](TESTING.md) · [Change and review process](../CONTRIBUTING.md) · [Draft review template](../.github/pull_request_template.md)
