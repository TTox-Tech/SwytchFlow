# SwytchFlow

[Start here](docs/START.md) · [Current state](docs/STATE.md) · [Build order](docs/PLAN.md) · [Pilot walkthrough](docs/PILOT.md) · [Contributing](CONTRIBUTING.md)

Offline Rust CLI pilot. Synthetic data only. Use a private directory outside the checkout and a dedicated SQLite file. One trusted OS user owns the entire file. Data is plaintext and arguments may appear in shell history. No remote services or credentials.

Build with Rust 1.100.1 and run bash verify.sh. Invoke the binary with a database path and workspace name followed by one operation.

| Operation | Fields in order |
|---|---|
| setup | locale, currency, zone, opening and closing minutes from midnight |
| brand | brand name, sample email, address, account alias |
| select | brand name, current revision from show |
| show | none |
| preview | editor or consultant |

Supported locales are hi-IN, en-IN and en-US. Use INR or USD and Asia/Kolkata, America/New_York or UTC. Choose one daily interval within 0–1440. Identical setup retries preserve existing data. Conflicting setup is rejected.

See [plan](docs/PLAN.md), [verification](docs/STATE.md) and [fix history](docs/FIXES.md).

## Linux desktop

Use Rust 1.100.1, pkg-config, GTK 3 and WebKitGTK 4.1 development libraries. Build with `cargo build --locked --bin desktop` and launch `target/debug/desktop`. Local state lives in the user data directory under swytchflow/workspace.db. Keep the directory private. Use the CLI with that same path only if you intend to access that workspace.

Choose a workspace name, locale, currency, zone and hours. Add a brand under Brands and select it. Review the identity and choose contact fields. Prepare a new review whenever fields change. Approve or decline the exact version. Review records expire after 24 hours. This decision covers only the local layout. It grants no external permission. Use Preferences to edit the business settings or Brands to edit the active identity. The CLI also supports `edit REVISION LOCALE CURRENCY ZONE START END`.

[Native desktop](docs/screenshots/native.png) · [Setup](docs/screenshots/setup.png) · [Overview](docs/screenshots/overview.png) · [Brands](docs/screenshots/brands.png) · [Layout](docs/screenshots/layout.png) · [Recipes](docs/screenshots/recipes.png)
