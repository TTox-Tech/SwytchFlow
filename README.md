# SwytchFlow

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
