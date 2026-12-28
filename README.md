# SwytchFlow

A CRM for any business that keeps its records on your own computer. An AI assistant can work in it
and write emails and meetings, and nothing goes out until you approve it.

**Status: day 1 of a beta.** Contacts, deals, tasks, notes, history with undo, and approvals work.
No app is connected yet, so an approved draft answers "Gmail is not connected yet." Settings › Apps
lists what is planned.

## Run it

You need Rust, Node 22 and, on Ubuntu, `libwebkit2gtk-4.1-dev libgtk-3-dev
libayatana-appindicator3-dev librsvg2-dev libsecret-1-dev`.

```sh
node scripts/fetch-swy.mjs linux-x64     # the pinned Swytchcode CLI, checked by its hash
cargo run -p swytchflow-app
```

Without a system keychain, start it with `SWYTCHFLOW_PASSPHRASE` set.

## Where things are

| Path | What it is |
|---|---|
| `crates/core/src/crm` | Records, history, undo, and the outbox that sends an approved draft at most once |
| `crates/core/src/mcp.rs` | The 15 tools the assistant has. None of them sends, approves or removes |
| `app/src-tauri` | The desktop app's commands |
| `app/ui` | The window: plain HTML, CSS and JavaScript, no build step |
| `policies` | The rules installed in Swytchcode. This version allows no call |

## Check it

```sh
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
python3 -I tests/policy_pack.py app/src-tauri/binaries/swy-x86_64-unknown-linux-gnu
node tests/ui_smoke.cjs                  # needs Playwright with its Chromium
```

Licensed under Apache-2.0. Built from parts of
[SwytchDrive](https://github.com/TTox-Tech/SwytchDrive); see [NOTICE](NOTICE).
