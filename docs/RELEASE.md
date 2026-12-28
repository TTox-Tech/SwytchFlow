# Release and rollback

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

No release artifact exists. Future release notes must link exact source revision, supported targets, compatibility, schema changes, known gaps, upgrade instructions, rollback limits and verified evidence.

## Gates
1. Rebuild independently from public source. Run [Build and supply-chain gates](DEVSECOPS.md) and the complete [Verification strategy](TESTING.md) matrix. Check [Open-source provenance](LICENSES.md).
2. Rehearse install, update, uninstall behaviour and data preservation. Verify offline demo, export and restore.
3. Produce signed source and binary artifacts, checksums, dependency manifest and provenance. Confirm signatures against the maintainer's trusted key. Reference images by immutable digest.
4. Publish only through authorized maintainer action. Record public identifiers and observed installation results in [Current state](STATE.md).

## Rollback
Stop new dispatch first. Retain the previous compatible build and snapshot. Verify schema readability and pending operations before switching. Never replay a payment or publication as part of rollback. If no safe downgrade exists, use an isolated recovery profile and a forward remedy. See [Reliability, incidents and business exit](RECOVERY.md).

## Referenced from
