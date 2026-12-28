# Coding standards

SwytchFlow follows SwytchDrive's rules. This page is taken from SwytchDrive's `CONTRIBUTING.md`,
`DEVSECOPS.md`, `THREAT-MODEL.md` and `UX-FLOWS.md` at `3558be6`, and adapted for a CRM.

**Still to add:** the owner's `AGENTS.md`. It is not in the GitHub repository, only on the owner's
computer. Where it differs from this page, `AGENTS.md` wins.

## Before writing code

Stop at the first step that answers the need:

1. Does this need to exist?
2. Is it already in this codebase?
3. Does the standard library do it?
4. Does the platform do it (browser, system keyring, the provider)?
5. Does an installed dependency do it?
6. Can it be one line?
7. Only then, the least code that works, with a small test if it has logic.

Never cut checks on outside input, data-loss handling, security or accessibility.

## Never and always

| Never | Always |
|---|---|
| Call a provider outside a connector and the outbox | Add a new method to the allowlist, with a test |
| Let the assistant approve, send or remove | Treat assistant output as untrusted |
| Log secrets, message text or customer details | Show untrusted text with `textContent` |
| Loosen a rule quietly | Name it in `policies/CHANGES.md` and update `PACK.sha256` |
| Query inside a loop | Follow the no N+1 rules in [ARCHITECTURE.md](ARCHITECTURE.md) |

## Code

- Rust: `rustfmt` defaults. Errors through `anyhow`, with context in plain English.
- Screens: plain HTML, CSS and JavaScript, no framework. Colours and fonts come from SwytchFlow's
  own design, not SwytchDrive's.
- Words: short and specific. Buttons are verbs. Say what is safe, such as "Nothing has changed."

## Commits

- One signed commit for each independent change. A pull request can hold many.
- A typed subject under 72 characters.
- The message gives the reason, what changes and how it was checked. A small wording fix can fit in
  the subject.
- Tests and matching docs go with the change. Security changes stay separate.
- No assistant credits, chat links or session ids in branches, commits or pull requests.
- Owner's commits use the owner's identity and signature.

## Before a pull request is ready

- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] Screen tests, policy pack tests and `cargo deny check`
- [ ] New logic has a test, and a fixed bug has a test that failed before
- [ ] Screens: screenshot, keyboard-only check and contrast check
- [ ] A new outside connection is added to the threat model
- [ ] New GitHub Actions are pinned to a full commit
- [ ] One table row per change: reason, commit, check and result, docs updated
- [ ] What was not checked is written down

## Records

| When | Update |
|---|---|
| A bug is found or fixed | A fix log: trigger, cause, fix, test, lesson |
| A feature or safeguard changes | Its guide or the threat model |
| Something starts or stops working | A current-state page, with date and evidence |

## Where SwytchFlow falls short today

- Commits on `feat/crm-desktop` are signed by the assistant's identity, not the owner's.
- Many of their messages have only a subject, without the reason and the check.
- There is no fix log, current-state page, threat model or contributor guide on that branch yet.
- The nightly security scans SwytchDrive runs are not set up here.

These are closed in Sprint 1, before new features.
