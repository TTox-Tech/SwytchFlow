# SP01 runtime and persistence

[Guide](../START.md) · [Desktop commands](../DESKTOP.md) · [Proposed architecture](HLD.md)

The desktop and CLI share Rust storage logic. The desktop uses GTK 3 and WebKitGTK. It embeds the page and fonts at compile time. It has no loopback server. The CLI operates on a file path chosen at invocation. The desktop opens the private user data directory. Pointing them at different files creates independent workspaces.

~~~mermaid
flowchart LR
  Page[Embedded page] -->|JSON| Bridge[WebKit handler]
  Bridge --> Worker[Blocking worker]
  Worker --> Dispatch[Store.desktop]
  Dispatch --> Core[Store and Workspace]
  CLI[CLI] --> Core
  Core --> DB[(SQLite)]
  Dispatch -->|Snapshot| Page
~~~

## Follow a change

1. [UI](../../ui/app.js) sends one request and waits. The [bridge](../../src/bin/shared/mod.rs) opens the file on a worker. Errors become a generic failure response.
2. [Dispatcher](../../src/desk.rs) validates a request of at most 4096 bytes. It resolves the named workspace and rejects unknown operation fields. The [core](../../src/lib.rs) validates settings and executes revision checks inside transactions.
3. A layout proposal increments the workspace revision and records a field list. A repeat of the same immediately preceding proposal can reuse the version. Preparing a layout changes the draft. It never rewrites contact data.
4. The decision transaction recomputes the plan digest, checks the submitted digest and stores the first response. The owner must prepare a new version after decline or expiry. A hash cannot authenticate someone with write access to the file.
5. The dispatcher reads a snapshot and records the last workspace. A committed mutation can survive a lost response. Reopen and inspect the revision before retrying a failed operation.

## SQLite inventory

| Table | Identity and fields | Integrity boundary |
|---|---|---|
| workspaces | id, unique name, revision | Name lookup selects scope. Revision starts at 1. |
| preferences | ws, locale, currency, zone, start, end | Created on setup. One daily interval in minutes. |
| brands | ws + name, email, address, alias | Alias is unique within a workspace. |
| selection | ws, name | Composite foreign key requires the brand in this workspace. |
| contacts | ws, name, nullable brand | The scoped_contacts index supports counts. No brand foreign key or contact id exists yet. |
| layouts | ws + rev, brand, fields | Brand must exist. JSON field order is part of the plan. |
| decisions | ws + digest, plan, approved, at | The first answer is immutable through the application. Time is local Unix seconds. |
| desktop_session | slot, ws | Slot 1 remembers the last successful desktop snapshot. |

Opening the store enables foreign keys and adds a nullable brand column to older contacts. Without a selection only unassigned rows count. A selected brand excludes unassigned rows. This is application scoping within one trusted OS account. The file is plaintext.

Before SP02, settle stable record identity, handling of unassigned imports, restore conflicts and verification of a recovered copy. The [target data model](../database/README.md) is a design reference. Do not execute it against the pilot file.
