<div align="center">

<picture>
  <source media="(prefers-reduced-motion: reduce) and (prefers-color-scheme: light)" srcset="assets/brand/logos/lockup-light.svg">
  <source media="(prefers-reduced-motion: reduce)" srcset="assets/brand/logos/lockup-dark.svg">
  <source media="(prefers-color-scheme: light)" srcset="assets/brand/logos/lockup-light-animated.svg">
  <img src="assets/brand/logos/lockup-dark-animated.svg" alt="SwytchFlow" width="480" height="80">
</picture>

**A desktop CRM in development for Linux and Windows**

[Start here](docs/START.md) · [Current state](docs/STATE.md) · [Build order](docs/PLAN.md) · [Pilot walkthrough](docs/PILOT.md) · [Contributing](CONTRIBUTING.md)

Offline Rust CLI pilot. Synthetic data only. Use a private directory outside the checkout and a dedicated SQLite file. One trusted OS user owns the entire file. Data is plaintext and arguments may appear in shell history. No remote services or credentials.
AI prepares the follow-up. You decide what gets sent.

</div>

# SwytchFlow

[Brand kit](assets/brand/) · [Brand guide](assets/brand/Brand-guide.pdf) · [Logo sheets](assets/brand/Boards/Comparison.pdf)

SwytchFlow is being built for agencies and small service teams. It will help you review new leads, draft replies, suggest meetings and prepare payment links. You’ll see the recipient and the details before you approve an outgoing action.

**Status: beta, not released.** Contacts, companies, deals in several pipelines, tasks, calls and meetings,
consent, history with undo, approvals and encrypted backups work. No app is connected yet, so an approved draft
answers "Gmail is not connected yet." What is tested and what is not is in [docs/STATE.md](docs/STATE.md).

## Install it

Installers for Linux and Windows are built for trying out; see [docs/INSTALL.md](docs/INSTALL.md). There is no release yet.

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

## Explore the design

[Download the repository ZIP](https://github.com/TTox-Tech/SwytchFlow/archive/refs/heads/main.zip), extract it and open [preview.html](assets/brand/preview.html) in your browser. Try editing, skipping or approving a sample reply. The demo works offline and sends no email.

![SwytchFlow approval card with a draft reply, recipient, and controls to approve, edit or skip](assets/brand/Design/approval-dark.png)

## Use the kit

- [Logo files](assets/brand/Logo/) and [app icons](assets/brand/Icons/)
- [Light and dark animations](assets/brand/logos/) with static alternatives for reduced motion
- [Design tokens and components](assets/brand/Design/) and [interface icons](assets/brand/UI/)
- [Voice and copy](assets/brand/Voice/Copy.md) and [launch artwork](assets/brand/Launch/)

Run `python3 assets/brand/Tools/check.py` to verify the kit. Keep the [font licences](assets/brand/Fonts/) with redistributed fonts.

Licensed under Apache-2.0. Built from parts of
[SwytchDrive](https://github.com/TTox-Tech/SwytchDrive); see [NOTICE](NOTICE).
