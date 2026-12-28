# Build and supply-chain gates

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Before introducing a dependency
Record why standard or existing facilities are insufficient. Evaluate source, maintenance, target architectures, offline availability, license, transitive dependencies, known advisories and rollback. Prefer existing reviewed cryptography. Validate media and model licenses independently of the engine.

## Future CI lanes
- Source · formatting, Rust lint with warnings denied, locked workspace tests, policy validation and deterministic fixtures.
- Safety · agent conformance, permissions, sensitive log checks, migration compatibility and crash recovery.
- Supply chain · pinned action revisions, locked tool versions, verified downloads, dependency review, RustSec, OSV, relevant bundled runtime advisory scan and container scan.
- Interface · mocked browser smoke, accessibility and native desktop evidence.
- Packaging · build provenance, dependency inventory, signatures, clean installation and update rehearsal.

Record failures with exact revision and scope. Never weaken a gate for a green status. Track unavailable upstream fixes with reviewer, impact, mitigation and review date. A new unsupported advisory cannot be silently accepted. See [Security reporting and support](../SECURITY.md) and [Release and rollback](RELEASE.md).

## Referenced from
[SwytchDrive reference coverage](COVERAGE.md) · [Change and review process](../CONTRIBUTING.md) · [Section 10 verification crosswalk](VERIFICATION.md) · [Verification strategy](TESTING.md) · [Release and rollback](RELEASE.md) · [Change and review process](../CONTRIBUTING.md)
