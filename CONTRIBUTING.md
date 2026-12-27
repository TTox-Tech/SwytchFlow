# Change and review process

[SwytchFlow](README.md) · [Handbook directory](docs/INDEX.md) · [Delivery plan and build status](docs/PLAN.md) · [Current state](docs/STATE.md)

## Documentation proposals
Identify a user outcome, scenario ID, owner and evidence. Verify overlapping work before claiming an identifier. A new capability needs feasibility, data and billing implications, failure cases, accessibility and an independent acceptance check. A change that affects several documents uses links from each affected reader path.

## Development
For new changes, begin from the latest verified main in a neutral branch. Use small typed commits under 72 characters with one independent change each. Separate security, standalone tests and documentation. Preserve genuine authorship, use the maintainer-approved identity and signing arrangement and keep trailers out. Authors never land changes on main. The maintainer controls signing and landing. No force-pushing existing branches.

A draft review includes [Draft review template](.github/pull_request_template.md), exact proof counts, failed attempts, remaining gaps and visual evidence when relevant. Check the full outgoing history. Run every required suite and scanner without weakening it. [Release and rollback](docs/RELEASE.md) requires a clean rehearsal against the exact base and artifact.

## Change record
Record why the issue matters, observed behaviour, scope, rejected alternatives, verification environment, commands when a runnable project exists, before-and-after results, remaining risk, rollback and evidence links. Update [Current state](docs/STATE.md) and [Delivery plan and build status](docs/PLAN.md) together. A genuine defect also needs [Defect history and lessons](docs/FIXES.md).
