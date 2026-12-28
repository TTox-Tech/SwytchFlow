# User flows

**SP01 implementation** · [Runtime and tables](architecture/RUNTIME.md) · [Local operations](DESKTOP.md) · [Evidence](STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## First session
Offer Start a project, Import existing work or Try a sample. Keep samples isolated. Ask only for language, timezone and the first task. Request currency when the first price appears. Let the user leave and resume. Do not make provider sign-in a prerequisite to a local draft.

## Two interaction modes
Manual mode uses a wizard with no chat. Agentic mode uses the Console with status above the conversation, one missing question at a time, typed controls and inline decisions. Switching preserves the draft and changes only presentation. Secret entry is a separate masked form. A manual user can finish during agent outage.

## Lifecycle
Inbox → contact selection → brief review → quote preview → acceptance evidence → milestone work → version review → delivery → balance → close. Each step offers an owner, blocker, next action and evidence. [Paper rehearsal for a paid project](WALKTHROUGH.md) supplies the complete data. Independent creators can skip client and money stages.

## Interrupted work
When returning, show what finished, what changed and what remains uncertain. Reopen a saved local draft without re-asking known fields. If authority changed, focus on the exact changed field and require review. A lost response leads to reconciliation, not a prominent resend button. See [Screen and interaction specification](ux/SPEC.md) and [Recovery and error catalogue](ERRORS.md).

Research question · [R01 · Mental models](research/R01.md)

Research question · [R39 · Choice design](research/R39.md)

## Referenced from
