# Hosted environment rehearsal

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Before the first action
Record revision, digest, policy, configured mode, resource limits and test data identity. Verify that no live credentials are present. Check that a sleeping desktop cannot falsely mark a job successful.

## Scenarios
1. Start from an empty volume. Confirm a single writer, healthy worker, reachable interface and zero external actions.
2. Run a large synthetic import on one CPU. Measure peak memory, UI responsiveness and oldest queue age. Cancel and resume.
3. Interrupt dispatch after acceptance in the fake provider. Restart and verify one reconciled effect.
4. Restore an older snapshot. Block outbound work until receipt reconciliation. Reject commands from the previous generation.
5. Revoke the client invitation. Confirm that a fresh session and any cached review route lose access.
6. Run an update and incompatible downgrade rehearsal. Preserve the last readable state.

## Results
All scenarios pending. Store measured results, logs with sensitive fields removed, screenshots and remaining uncertainty. [Reliability, incidents and business exit](RECOVERY.md) describes incident handling.

## Referenced from
