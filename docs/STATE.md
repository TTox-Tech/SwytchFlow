# SP01 verification

## Where we are

SwytchFlow is a separate Rust project. SP01 is a local synthetic pilot. [Runtime](architecture/RUNTIME.md) and [desktop contracts](DESKTOP.md) describe what runs. The [handbook](START.md) links future plans and evidence. Historical planning holds and name candidates predate the decision to build SwytchFlow. The proposed hosted API and production schema remain unimplemented.

## Recorded pilot checks

Linux · Rust 1.100.1 · locked rusqlite 0.44.0 with bundled SQLite · GTK 3 and WebKitGTK 4.1. Only synthetic data was exercised.

- `bash verify.sh` passed formatting, locked Clippy with warnings denied, 9 unit tests, 2 restart tests and locked build.
- `cargo build --locked --examples` builds the test bridge and native capture. Run `target/debug/examples/native` in a graphical desktop to write native.png using a dedicated temporary sample database. The window loads the production embedded page and SQLite bridge.
- `python tests/desktop.py` with Playwright and Chromium exercised keyboard-only creation, two brands, selection, layout review, approval, preference editing, invalidation, brand switch, decline and sample preview. See the [six views](../README.md#linux-desktop).
- Reopening restores the last workspace and approved fields. Selecting a foreign brand fails without advancing the revision. Legacy unassigned, East and West counts are 1, 1 and 2. Expired decisions cannot be reused. See [F-01 and F-02](FIXES.md).

Not verified here are hosted CI, release signing, the production distribution and licensing audit, paired pilot observations, full accessibility review, performance qualification, hosted storage and compatibility. Provider, agent, policy and migration suites require capabilities outside this offline pilot. No live service or account was used.
