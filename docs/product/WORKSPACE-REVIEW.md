# Workspace and trust review

Engineering review and proposed release gates. These are assignments for review, not sign-offs.

## Try the change

Open a deal, press Ctrl+J, type a draft with an agentic assistant and choose **Go agentic**.
Press Escape or **Back to manual**. The deal, draft and conversation should still be there.
Chat-only assistants offer **Focus chat**. Expanding the workspace grants no extra rights.
Drafts live in memory and clear on a new conversation. Saved messages use the existing chat store.
Open **Usage** beside Send. The ring measures Swytchcode calls. Hermes sign-in is evidence of an
access method only. Treat both model identity and remaining quota as unknown until confirmed.

[Settings](4-settings.png) · [Agentic workspace](5-agentic.png) · Browser fixtures

## Release order

| Priority and owner | Gap and change | Evidence required before release |
| --- | --- | --- |
| P0 · Backend and red team | Treat incoming leads, attachments and tool output as untrusted. Bind approval to the exact account, destination, body and action. Invalidate it after edits. | A lead asking to send or export cannot approve itself. Test edited recipients, double-click, expired access and restart after an uncertain send. Require reconciliation before retry. |
| P0 · Blue team | Inventory plaintext in exports, backups, notifications, logs, crash reports and assistant requests. Mask identifiers and show what leaves before connecting. | Use unique test strings. Verify logs and notifications omit them. Test locked keychain, account switch, restore and offline recovery. Audit action ID, approval, time and outcome without storing bodies or keys in logs. |
| P0 · DevOps and DevSecOps | Resolve outstanding dependency alerts, enforce signed release artifacts and verify downloaded tools before execution. | Check advisories against the lockfile, verify provenance, reject changed archives and test rollback on Linux and Windows. Keep real credentials out of CI. |
| P1 · Design and frontend | Settings sections now have icons. Add searchable settings, compact and comfortable spacing, pinned shortcuts and reset per workspace. | Test keyboard navigation, screen reader names, 200% zoom, dark mode and narrow panels. Check that switching while a reply streams preserves a single job, scroll position and approval queue. |
| P1 · Agent backend | Separate runner, provider, account and model. First verify Hermes with each configured route. Probe OpenClaw capabilities independently. | Select runner → provider → supported model. Show installed, needs setup, chat only or tools enabled. Confirm switching before sharing context. Never silently fall back to a different account. |
| P2 · Connectors | Add adapters for further runners and models after capability tests. Keep SAP and Salesforce data connections separate from model permissions. | Start with scoped read-only sandbox mapping, preview changes, check revocation and duplicate imports. Require distinct approval for writes. |

## Usage contract

Return source, account alias, model ID, scope, unit, used, limit, reset time, observed time and freshness.
Allow missing fields. Show calls, tokens, currency and rate windows separately. Display a percentage only
when both numbers cover the same unit, period and account. A local budget is labelled as such.
Swytchcode combines a cached account reading and local activity (crates/core/src/usage.rs).
Expose the observation time before calling it live. A provider rate window cannot establish monthly
credit. Test multiple keys, stale readings, zero remaining, offline mode and missing reset times.
Use read-only metadata where available. Do not spend a generation to refresh the meter.
See [OpenAI limits](https://platform.openai.com/docs/guides/rate-limits) and
[Gemini limits](https://ai.google.dev/gemini-api/docs/rate-limits).

## Post-quantum migration

1. Security and backend inventory every key, library, algorithm, data lifetime, backup, transport
   and signer. Include the local vault, SQLCipher, account recovery, assistant gateway and updater.
   Test restoring old records before changing storage. Keep recoverable, versioned backups.
2. Define endpoints and who can read data at each hop. Cloud inference needs readable input at
   the provider. Offer local-only processing with network access denied for sensitive workspaces.
   Verify with network observations. Document third-party transport separately.
3. On connections we control, evaluate supported hybrid key establishment with ML-KEM in maintained
   libraries. Prototype on an isolated channel. Record negotiation, reject silent downgrade under
   strict policy and test old-client compatibility, latency and recovery.
4. Evaluate ML-DSA or SLH-DSA for release signatures alongside platform signing. Test key rotation,
   tampered downloads, revocation and rollback. Require independent review before enabling any claim.
   Key establishment and signing solve different problems. Neither alone encrypts a database.

Reference: [NIST FIPS 203, 204 and 205](https://csrc.nist.gov/News/2024/postquantum-cryptography-fips-approved).
