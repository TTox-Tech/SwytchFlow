# Local desktop boundary

One trusted OS user owns one SQLite file. This is an offline synthetic pilot. Neither brand selection nor a workspace name authenticates a principal. Protect the entire data directory. Do not use live contact data.

The embedded page uses a local WebKit message handler. Each JSON request is limited to 4096 bytes. The shell dispatches SQLite work off the GTK thread. No remote content, provider operations or external permissions are required. The Rust dispatcher owns validation. Rendering uses text nodes. Errors keep the form available for correction or reload.

- setupWorkspace maps to create with workspace, locale, currency, zone and minute offsets start and end. The name and matching settings permit retry. A conflicting retry fails. List returns the most recent workspace first. Open loads a consistent snapshot.
- Edit and select require rev. Brand adds an immutable brand name. Identity edits the active brand email, address and account alias with a revision check. Contact totals use the selected brand. Old unassigned contacts remain unassigned.
- proposeLayout maps to layout with rev and ordered fields for Contact. Name is required. Email, Phone and Company are optional and unique. The next revision records a draft. Immediate identical retries for the same base reuse the draft. A visibility change preserves the underlying records.
- Decide compares a SHA-256 digest of the versioned local plan within a transaction. The plan binds workspace, revision, identity, settings, action, entity and fields. The first decision is immutable. A mismatch fails. Expired or declined drafts need a fresh review before acceptance. The digest is a consistency check, not a signature or protection against a database owner.
- Sample accepts editor or consultant and returns synthetic display text without inserting a contact.

Storage adds a nullable contacts.brand, an index on workspace and brand, layouts keyed by workspace and revision, decisions keyed by workspace and digest, and a single desktop_session pointer. SQLite foreign keys are enabled. No hosted API, network sessions, account verification, encrypted storage, agent execution or provider calls are implemented.
