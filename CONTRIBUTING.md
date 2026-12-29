# Contributing to SwytchFlow

SwytchFlow holds other people's customer data and sends messages in their name. The bar is: nothing
lost, nothing leaked, nothing sent that a person did not approve.

Read [the current state](docs/STATE.md) and [the threat model](docs/THREAT-MODEL.md) first. The
product plan, architecture and full standards are in `docs/product`.

## Write the least code that solves the whole problem

We follow [Ponytail](https://github.com/DietrichGebert/ponytail). Before writing code, stop at the
first step that holds:

1. Does this need to exist?
2. Is it already in this codebase?
3. Does the standard library, the browser or the operating system do it?
4. Does a dependency we already have do it?
5. Only then, the minimum that works.

A known limit gets a comment: `shortcut: <the limit>, <when to replace it>`.

Never cut: checks on input we did not write, handling of data loss, security, accessibility.
Every branch, parser and fix gets a test.

| Never | Always |
|---|---|
| Send, approve or erase from a tool the assistant has | Put it in the outbox, where a person decides |
| Read a whole table to show one screen | Use a page or one record, and add the screen to `screens()` in `crm/tests.rs` |
| Let one part of the CRM reach into another | Keep to the list in `crm/layers.rs` |
| Show untrusted text as HTML | Use `textContent`, through `el` in `ui.js` |
| Log a customer's data or a secret | Log what happened and how often |
| Change a released database step | Add a new step in `crm/schema.rs` |

## Change something

1. Branch with a neutral name: `feat/`, `fix/`, `security/`, `docs/`, `test/`, `ops/`, `ci/`, `deps/`.
2. One independent change per commit, with a typed subject under 72 characters. The message gives the
   reason, what changes, how it was checked and what was not.
3. No assistant or tool credits, chat links or session ids in branches, commits, pull requests or docs.
4. Open the pull request as a draft and fill in the template.

## Before review

- [ ] `cargo test --locked --workspace`
- [ ] `cargo clippy --locked --workspace --all-targets -- -D warnings`
- [ ] `node tests/ui_smoke.cjs`
- [ ] `python3 -I tests/policy_pack.py app/src-tauri/binaries/swy-x86_64-unknown-linux-gnu`
- [ ] A new GitHub Action is pinned to a full commit
- [ ] A fix has an entry in [the fix log](docs/FIXES.md)
- [ ] A capability that starts or stops working is in [the current state](docs/STATE.md)
- [ ] A new way in or out of the app has a row in [the threat model](docs/THREAT-MODEL.md)
- [ ] A screen change has a screenshot and works with the keyboard alone

Report a security problem privately to contact@ttox.tech, not in an issue.
