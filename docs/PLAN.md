# Build status

SP01 · Offline pilot implemented and locally exercised on Linux. U001 covers setup, editing and reopen. U002 covers scoped identities, local layout review and stale decisions. U003 covers read-only sample recipes. See [evidence](STATE.md), [contracts](DESKTOP.md) and [fixes](FIXES.md).

SP01 pilot and release gates remain open for audience validation, dependency redistribution review, production storage assurance, compatibility policy and hosted CI. SP02 import and recovery have not started.

## Next review

[SP02](sprints/SP02.md) covers U004–U006. Before work begins, review [storage constraints](architecture/RUNTIME.md#sqlite-inventory), [import contracts](api/OP00.md) and [recovery](RECOVERY.md). The proof must include a duplicate, a malformed price, refusal of optional access and comparison after restore to a clean profile.

## Phase order

[Guide](START.md) · [Sprint cards](SPRINTS.md) · [Acceptance gaps](GAPS.md) · [Research queue](research/remaining-10.csv)


- [00 · Portable workspace](phases/P00.md) · U001–U006 · SP01 pilot, SP02 proposed
- [01 · Offline engagement](phases/P01.md) · U007–U019 · Proposed
- [02 · Assisted intake](phases/P02.md) · U020–U026 · Proposed
- [03 · Client acquisition](phases/P03.md) · U027–U034 · Proposed
- [04 · People and delivery](phases/P04.md) · U035–U043 · Proposed
- [05 · Creative production](phases/P05.md) · U044–U051 · Proposed
- [06 · Distribution](phases/P06.md) · U052–U057 · Proposed
- [07 · Financial operations](phases/P07.md) · U058–U071 · Proposed
- [08 · Calls and reception](phases/P08.md) · U072–U077 · Proposed
- [09 · Additional professions](phases/P09.md) · U078–U088 · Proposed
- [10 · Operations and exit](phases/P10.md) · U089–U097 · Proposed

## Done criteria
Complete all referenced cases and exceptions, demonstrate recovery and confirm that no earlier control regressed. Record evidence grade in [Verification strategy](TESTING.md), residual gaps in [Open questions and release blockers](GAPS.md), UI status in [Design evidence register](ux/STATUS.md) and actual behaviour in [Current state](STATE.md). A merged change alone does not establish a live capability. If a dependency cannot be validated, keep the affected operation unavailable and explicitly describe the remaining manual path.
