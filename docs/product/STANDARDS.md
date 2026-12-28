# Coding standards

SwytchFlow follows SwytchDrive's rules. Read this before the first change.

Taken from SwytchDrive's `CONTRIBUTING.md` and its docs, and from its earlier, more detailed
contributor rules, which were removed on 21 December 2026 and still sit in the local history. Where
the two differ, `CONTRIBUTING.md` wins. The last section lists what is changed for a CRM.

## 1. Start of every session

1. Read this page, then the current state, the [plan](README.md), the fix log and the docs for the
   area being changed.
2. Look at the last 30 commits on `main` and the open pull requests, so no work is done twice.
3. Take the next sprint in order. Do not reorder or invent one unless the owner asks.

Never claim more than the current-state page says. A test with a fake service is not a live result.

## 2. Hard rules

1. Never push to `main`, never merge, and never close someone else's pull request.
2. Never force-push a branch someone else made, and never rewrite `main`.
3. One independent change per commit, with a typed subject under 72 characters. Security changes get
   their own commit.
4. No assistant, model or tool credit, chat link or session id in branch names, commits, pull
   requests, comments or docs. Product features that connect an agent are named as usual.
5. Every fix gets a number in the fix log: trigger, cause, fix, test, lesson.
6. The current-state page changes in the same pull request as the behaviour.
7. Never skip, weaken or switch off a test or scanner to get green. Fix the cause.
8. Never delete anything at a provider.
9. Every call to a provider goes through a connector and the outbox.
10. Secrets never reach the assistant, the logs, the chat or the repository. Keys go to the system
    keyring, or the passphrase vault.
11. Build the obvious neighbours. A job needs cancel and progress. A form needs validation and
    errors. A setting needs a way to change it later.
12. Pick the sensible default and say so in one line. Ask only before something that cannot be undone.
13. Do not install software on the owner's machines, and do not contact anyone outside the project.

## 3. Before writing code

This is the working style of [Ponytail](https://github.com/DietrichGebert/ponytail), which the owner
chose on 28 December 2026: solve the whole problem with the least new code.

First check that it is possible: official docs, the pinned tools, free limits, paid needs, licences,
security and the whole flow. Then stop at the first step that answers the need:

1. Does this need to exist?
2. Is it already in this codebase?
3. Does the standard library do it?
4. Does the platform do it (browser, system keyring, the provider)?
5. Does an installed dependency do it?
6. Can it be one line?
7. Only then, the least code that works, with a small test if it has logic.

Never cut checks on outside input, data-loss handling, security, accessibility or anything the owner
approved in the plan or the mockup.

- List every caller, test, fixture and doc the change must reach, and finish all of them.
- No wrapper, option or "for later" code that nobody asked for. Deleting beats adding.
- Comment only the why that the code cannot show, in as few words as it takes.
- A shortcut with a known limit is marked `shortcut: <the limit>, <when to upgrade>`.
- End a pull request with what was skipped, what was not checked and any risk.

## 4. Rust

- `rustfmt` defaults, and `cargo clippy --workspace --all-targets -- -D warnings` is clean.
- Errors through `anyhow`, in plain English that tells the person what to do next. Errors a person can
  meet have a code. Codes are never reused.
- No blocking work inside an async window command. It goes through the app's `blocking()` helper.
- Every outside call has a deadline.
- Read lists as a stream or a page. Never hold a whole list twice, and never rewrite a whole file for
  one item. Batch work has a time test that runs on one CPU.
- Save the job before its next step, so a crash can resume. Write to a temporary file, then rename.
- Logic with a branch, loop, parser or security gets a unit test beside it. A fix gets a test that
  fails first.
- No query inside a loop. See [ARCHITECTURE.md](ARCHITECTURE.md).

## 5. Screens

- Plain HTML, CSS and JavaScript modules. No framework, no bundler, no new npm package in the app.
- All window text lives in `app/ui/js/strings.js`.
- State the backend owns is read from the backend, not kept only in the window.
- The backend pushes events. Screens do not poll.
- Outside text is shown with `textContent` only.
- Never write an agent's name into general text or logic. Say "Assistant", and name the provider once
  where it is set up.
- Words are short, specific and calm. Buttons are verbs. Say what is safe, such as "Nothing has
  changed." No hype, emoji or exclamation marks.
- WCAG 2.2 AA: contrast at least 4.5 to 1, touch targets at least 44 px, everything by keyboard, and
  every new screen in the automatic accessibility test.

## 6. Security

- File names, imported cells, provider data and all assistant output are untrusted.
- An approval belongs to the exact content. Any change cancels it. Requests expire after 24 hours.
- A new provider method goes in the code list and the policy allowlist, with a test. A looser rule is
  named in `policies/CHANGES.md`.
- A new outside connection gets a row in the threat model.
- Use the existing encryption code. Do not invent a format. Old files stay readable.
- Actions are pinned to a full commit, and tools to a version and hash. New packages must pass every
  scanner and the licence list.
- An unfixed advisory is recorded with a reason and a review date, never hidden.

## 7. Commits and pull requests

- Branch from the latest `main` with a neutral name: `feat/`, `fix/`, `security/`, `docs/`, `test/`,
  `ops/`, `ci/` or `deps/`.
- The commit message gives the reason, what changes, how it was checked and what was not.
- The identity and signing rule is the one in SwytchDrive's `CONTRIBUTING.md`. The owner signs what
  lands on `main`.
- Pull requests open as drafts. The description has one row per change: reason, commit, check and
  result, docs updated. Then what is still unchecked.
- A finished pull request comes with one command for the owner that signs the commits and lands them,
  tested in a scratch copy first.

## 8. Done means

- [ ] It does what the ticket's "Done when" says, with its obvious neighbours
- [ ] Every rule above holds
- [ ] Tests, clippy, screen tests, policy tests and `cargo deny check` pass, and CI is green
- [ ] Fix log, current state and affected docs match the code
- [ ] Screen changes have screenshots, a keyboard check and a contrast check
- [ ] What was not checked live is written down

A gap closes when its proof passes, not when its pull request merges.

## 9. What differs from SwytchDrive

| SwytchDrive | SwytchFlow | Why |
|---|---|---|
| Build the obvious neighbours (rule 11) | The same, but only the ones a person needs to use the feature safely: cancel, undo, errors. Other extras are named in the pull request, not built | Ponytail skips what nobody asked for |
| Tests for every branch, parser and fix | The same | Ponytail asks for one small test. SwytchDrive's stricter rule stays, because customers' data and sends are at stake |
| Dark only, its own colours and fonts | Light and dark, SwytchFlow's own design | It is a separate brand |
| No delete at all | A person can remove a CRM record and undo it. Permanent erase is a separate action by a person | Privacy laws give people a right to erasure |
| Every call through Swytchcode | Through Swytchcode, or our own connector behind the same interface | The owner asked for both |
| Manual mode has no chat | The assistant sits beside every screen and can be hidden | The CRM is one workspace |

## 10. Gaps closed in Sprint 1

`feat/records-foundation` (pull request 5) adds the fix log, the current-state page, the threat model, the
contributor guide, the security scans and approvals that expire after 24 hours. Still open:

- Older commits on `feat/crm-desktop` have only a subject, without the reason and the check.
- The nightly scans start once the workflow is on the default branch.
- CodeQL and dependency review need a paid plan while the repository is private.
