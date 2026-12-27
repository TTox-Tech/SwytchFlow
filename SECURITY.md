# Security reporting and support

[SwytchFlow](README.md) · [Handbook directory](docs/INDEX.md) · [Delivery plan and build status](docs/PLAN.md) · [Current state](docs/STATE.md)

There are no supported releases yet. A public release requires a tested confidential reporting channel, named triage owner, backup owner and support window. Until a channel is verified, do not post sensitive reports in public issues.

## Private report
Include affected version, effect, minimal synthetic reproduction, expected behaviour and whether real data or money may be affected. Omit live credentials, customer records and unredacted logs. Preserve evidence without reproducing an issue against another account.

## Triage
Assign an incident owner. For suspected unauthorized disclosure or duplicate money movement suspend affected dispatch first, then follow [Reliability, incidents and business exit](docs/RECOVERY.md). Assess exposure, issue a tested remedy, determine required communications with the owner and publish a sanitized advisory when safe. Track regressions through [Defect history and lessons](docs/FIXES.md) and [Threat model and safety case](docs/THREAT-MODEL.md).

## Referenced from
[SwytchDrive reference coverage](docs/COVERAGE.md) · [Build and supply-chain gates](docs/DEVSECOPS.md) · [Defect history and lessons](docs/FIXES.md)
