# Optional hosting and deployment

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Deployment choices
Desktop-only keeps data local. It cannot guarantee callbacks or scheduled execution while asleep. Optional self-hosting adds authenticated ingress, an authoritative database, durable worker and client-facing review service. A disposable demonstration environment uses synthetic data only.

## Readiness
Confirm available CPU, memory, disk, supported architecture, encrypted transport, accurate time, persistent volumes, secret provisioning, backup destination and approved ingress. Prefer a pinned signed artifact by digest. Use a nonprivileged runtime with limited mounts. Keep administrative access separate from client surfaces. Never embed owner infrastructure details.

## Authority transfer
Pause dispatch, finish or reconcile unknown operations, snapshot history and artifacts, compare record counts and digests, establish new writer generation and verify that the previous writer is fenced. Only then reopen dispatch. If checks fail, keep both sides read-only until a single writer is established. [Hosted environment rehearsal](VM-ACCEPTANCE.md) owns proof.

No actual image, command, host or credentials are supplied in this planning edition.

Research question · [R21 · Offline work](research/R21.md)

## Referenced from
