# Technical design

How each part of SwytchFlow is built, so that it stays fast with a lot of data and any part can be
changed without breaking the others. Written 28 December 2026. This is a design. Only what is
marked "today" exists in code.

**Chhote mein:** Abhi ka code theek chalta hai par bade data par import slow hai. Naya design teen
kaam karta hai: database khud dhoondhe (app sab kuch na padhe), har screen gine hue sawaal pooche,
aur har feature alag dabba ho. Har rule ke peeche ek test hai jo tootne par build rok deta hai.

## 1. What is wrong today

Read from `feat/crm-desktop` at `1d38ef2`. Every row is encrypted by itself, so SQLite cannot filter,
sort or index anything except `kind` and `id`.

| Where | What happens | Cost |
|---|---|---|
| Add a contact | Reads every contact to check the email, and every company to match the name | Grows with the list, so an import grows with its square |
| Refresh a screen (`crm_view`) | Sends all contacts, companies, deals, tasks and drafts. The summary then reads deals, tasks and drafts again | Whole database on every refresh |
| Search | Decrypts every record | Whole database on every search |
| Notes of one contact | Decrypts all notes | All notes for one person's notes |
| Delete a contact or deal | Scans all children | Whole database |
| Undo | Reads every record, some three times | Whole database |
| Add a draft | Reads all drafts | All drafts |

Measured with a throwaway program, release build, in a cloud container:

| Contacts already saved | Add one | Refresh | Search |
|---|---|---|---|
| 500 | 2.6 ms | 3 ms | 3 ms |
| 1,500 | 7.4 ms | 8 ms | 8 ms |
| 3,000 | 14.3 ms | 15 ms | 15 ms |

Adding 3,000 contacts one by one took 29 seconds. Reads are fine at this size. Adds are the problem.

## 2. The storage decision

**Encrypt the whole database file with SQLCipher, and use normal tables, foreign keys and indexes
inside it.** The key still comes from the system keyring or the passphrase, as today.

Tried on 28 December with SQLCipher 4.21, five contacts per company, unique email, a page index and
a search index. Same container, so compare only the direction:

| | 10,000 contacts | 100,000 contacts |
|---|---|---|
| Import in one transaction, no history rows | 0.13 s | 1.8 s |
| 50 contacts from the middle, with company name | 0.05 ms | 0.05 ms |
| The same page with `OFFSET` | 0.05 ms | 0.45 ms |
| Find by email | 0.003 ms | 0.003 ms |
| Search by first letters, 50 results | 0.04 ms | 0.08 ms |

Times are the middle of 50 runs. The first run after opening took up to 6 ms. The test text could
not be found in the raw file. Real records, history and validation will add time, so the budgets in
section 6 are looser.

| Other choice | Why not |
|---|---|
| Keep row encryption and add keyed hashes for lookups | Exact match works, but sorting, ranges and part-word search do not. It also shows which rows share a value |
| Keep row encryption and hold everything in memory | Simple up to a few thousand records, slow to open and heavy after that |

Costs of this choice: the build is longer (it compiles OpenSSL), Windows must be proven, and old
databases need a one-time move. Ticket SF-01.1 does the move with a backup first. Provider sign-in
tokens stay in the vault, not in this file.

## 3. Modules

One rule holds the design together: **arrows point inward only.** A feature never reaches into
another feature's tables. It calls that module's public functions or listens to its events.

```text
 screens (app/ui)      one folder per screen, no business rules
      |
 commands (Tauri)      check input, call one use case, return one view
      |
 use cases             contacts, deals, tasks, quotes, campaigns, creator ...
      |                each owns its tables, rules, events and tests
 kernel                ids, time, money, permissions, events, jobs, outbox
      |
 ports                 Store, Clock, Secrets, Connector, Agent, MediaTool
      |
 adapters              SQLCipher, keyring, Swytchcode, own connectors, Hermes, FFmpeg
```

| Module | Owns | Others may use |
|---|---|---|
| `kernel` | Ids, money, dates, errors, event log | Everything here |
| `records` | Contacts, companies, custom fields, tags, consent | Look up by ids, search, change events |
| `sales` | Deals, pipelines, products, quotes, invoices | Deal by id, stage changed, invoice paid |
| `work` | Tasks, reminders, calendar | Add task, task finished |
| `outbox` | Drafts, approvals, sends, receipts | Propose a draft. Nobody else can send |
| `jobs` | Timed work, retries, limits | Enqueue, cancel |
| `connect` | Accounts, permissions, connector registry | Run a named action through a connector |
| `automation` | Rules and runs | Listens to events, proposes drafts |
| `creator` | Content, versions, placements, media | See [CREATOR-OS.md](CREATOR-OS.md) |
| `agent` | Assistant tools, budgets, traces | Tools call use cases, never tables |

**Adding an app** means one new folder with four things: a manifest (name, sign-in, permissions,
limits, cost), the actions it can do, how to check a result, and the shared contract tests. No
other module changes. The registry finds it.

**Adding a feature** means one new module, one screen folder and one entry in the menu registry.
Turning it off in settings removes its screen, its jobs and its assistant tools.

A build check reads the dependency list and fails if a module imports one it may not.

## 4. Data and algorithms

`n` is all rows, `k` is the rows shown. "Tree" means a SQLite index lookup.

| Job | How | Work |
|---|---|---|
| Open a record | Primary key | log n |
| Email or phone already used? | Unique index on the cleaned-up value | log n |
| Match a company by name | Index on the cleaned-up name | log n |
| Any list, any sort | Keyset page: "50 rows after this one". Never `OFFSET` | log n + k |
| Filters and saved views | Allowed fields only, turned into SQL with parameters | log n + k with a matching index |
| Custom fields | One value table with typed columns: `(field, value, record)` index | log n + k |
| Search | SQLite FTS5 with prefix index, updated in the same transaction | Follows the matches, not n |
| Board | One page and one total per stage, in one query | Stages x k |
| Deal order on the board | A rank between its neighbours, so one move writes one row | 1 write |
| Totals on Today | Counts from partial indexes such as "open tasks by date" | Rows counted, not all rows |
| Reports | Grouped query on a read connection. Saved daily totals only if a report misses its budget | Rows in the date range |
| Timeline | One `activity` table with `(record, time, id)` index | log n + k |
| Import | Load file into a staging table, match with joins, write in batches, one undo entry | n log n, not n squared |
| Find duplicates | Compare only inside groups with the same email, phone or name key | Group size squared, groups capped |
| Undo | Each history row stores the before and after of what it changed | Rows changed |
| Due work | `(state, run_at)` index. One loop sleeps until the next item | log n |
| Automation loops | Every event carries its chain. A rule cannot run twice in one chain, depth limit 5 | Rules on that event |
| Send once | Unique key on the send, saved before the call | log n |
| Sync, later | Ordered change log and a "last seen" number per computer | Changes since last time |

## 5. No N+1

N+1 means one query for a list, then one more for every row in it. Fifty deals become 51 queries.

1. A list function returns everything its screen shows, using a join or one `WHERE id IN (...)`.
2. Loading by id inside a loop is not allowed. Modules offer `by_ids`, not only `by_id`.
3. Each screen gets its own small view. No command returns the whole database.
4. A change returns what changed. The screen updates those rows and does not reload everything.
5. Long lists draw only the rows on screen.
6. The assistant follows the same rules: list tools return short rows with a page limit.
7. Connector calls batch where the provider allows it, and respect its limits.

**The guard:** tests count queries. Each screen loads with 10 rows and again with 1,000, and the
query count must be the same. Another test reads SQLite's query plan and fails on a full scan of a
table that grows.

## 6. Budgets

Checked in CI with made-up data. A miss fails the build. Times are targets, not results.

| Action | 10,000 contacts | 100,000 contacts |
|---|---|---|
| Open the app to a usable Today | 2 s | 3 s |
| Any screen's data | 50 ms | 100 ms |
| Search while typing | 50 ms | 100 ms |
| Save one record | 30 ms | 30 ms |
| Import 10,000 rows | 10 s | 15 s |
| Queries per screen | 8 | 8 |

CI fails on counts and plans, which are steady. Times are compared with a wide margin, because CI
machines vary.

## 7. How the parts that touch the outside work

**One door out.** Every message, post, payment link and event is a draft in the outbox:

```text
draft -> waiting for approval -> approved -> sending -> sent
                                               |-> failed (safe to retry)
                                               |-> not sure (check with the provider, never resend blindly)
```

- Approval covers an exact copy: content, files, account, audience and time. Any change removes it.
- The send key is saved before the call. After a crash, "sending" becomes "not sure".
- The provider's own duplicate protection is used where it exists.

**Connectors.** One interface: `check`, `prepare`, `run`, `confirm`, `undo` if possible. Shared code
does limits, waits between retries, a pause after repeated failures and safe logs. Swytchcode is one
adapter, and our own connectors are another. The rest of the app cannot tell which is used.

**What leaves the computer.** Each action lists the fields it needs, and only those are sent. A
Swytchcode call never carries the contact list, notes or deal history.

**Long work** (import, video export, upload, sync) runs as a job with progress, cancel and resume.
Screens never wait on it. Reads use their own connections, so writing does not block them.

**The assistant** gets a small set of tools. It can propose and cannot approve. Text from emails,
web pages and comments is treated as data, not orders.

## 8. Screens

- One folder per screen: view, state and actions. Shared parts come from one component set.
- Screens ask for a page and a filter. Search waits a moment while typing and drops old answers.
- No business rule lives in a screen, so mobile and web can use the same commands later.

### Phones

Three ways to use SwytchFlow on a phone. All three show the same screens and call the same commands.

| Way | Where the data is | Needs | Sprint |
|---|---|---|---|
| Sign in from the phone's browser | On the online server | Server, accounts, two-step sign-in | 17 |
| Pair the phone with the desktop app | On the desktop. The phone keeps only what it shows | A small relay, and the desktop switched on | 18 |
| Phone app from the store | On the phone, synced | Sync, Apple and Google developer accounts | 28 |

- The phone layout itself comes in Sprint 2, so a narrow window works before any of these exist. A
  test compares the list of actions on desktop and phone, and fails if the phone misses one.
- **Pairing:** the desktop shows a QR code that works once, for two minutes. Phone and desktop make
  their own keys, and both show the same number for the person to compare. Messages are encrypted
  between the two, so the relay passes them on and can't read them.
- Each phone has its own entry under Devices, its own permissions, and can be removed.
- Approving a send on a phone follows the same rule as on the desktop: the whole message on screen,
  and the approval covers that exact copy.
- Pairing over the same Wi-Fi without a relay was left out for now. Phone browsers allow the needed
  features only on trusted HTTPS pages, which a desktop app on a home network can't easily offer.

## 9. Order of work

| Step | Sprint |
|---|---|
| SQLCipher tables, indexes and the move from the old file | 1 |
| Query-count and query-plan tests | 1 |
| Module folders and the dependency check | 1 |
| Pages, filters and search on the new store | 4 |
| Import in batches | 7 |
| Jobs that survive a restart | 13 |
| Phone sign-in, pairing, store app | 17, 18, 28 |
| Budgets at 100,000 contacts | 27 |

## 10. Still to prove

- SQLCipher building and running in the Windows installer.
- Moving a real old database, including one that stops halfway.
- Real screen times on a normal office computer. All numbers here come from a container.

Sources: [SQLCipher performance](https://www.zetetic.net/sqlcipher/performance),
[SQLite FTS5](https://sqlite.org/fts5.html).
