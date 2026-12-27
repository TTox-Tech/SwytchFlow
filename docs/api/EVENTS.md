# Push events, jobs and callback delivery

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Local push and hosted catch-up
Push small post-commit notices to subscribed authorized clients. Each notice carries an opaque event ID, subject reference, subject revision, kind and timestamp. Use listEvents only for initial recovery or sequence gaps. The returned checkpoint identifies an authorized position, not a globally visible event count. Client code must tolerate repeat notices. If a terminal event arrives before an earlier progress event, re-read the latest durable job.

## Event families
- proposal.changed and decision.recorded · refresh review details and move focus away from stale approval.
- job.progress, job.blocked and job.finished · refresh durable counters. Unknown total remains absent. Never reconstruct a financial record from UI events.
- operation.unknown and receipt.recorded · reconcile and update the scoped receipt. No resend on an unknown event.
- membership.revoked and consent.withdrawn · immediately close affected views, purge transient client access and re-read scope before work.
- budget.changed and dispatch.held · update charge visibility and stop unstarted work.

## External callbacks
The provider-specific receiver is a separate ingress, not a generic trusted write endpoint. Before parsing business values, apply body limits, verify original bytes with the configured provider mechanism, validate scope and replay protections, then durably store the authenticated event ID. Acknowledge only durable acceptance. Duplicate valid events return the provider's recognized success without another business effect.

Route unmatched events to a restricted review queue. Resolve ambiguous status with a governed lookup. Store only permitted evidence. Forwarding a webhook payload into an agent is forbidden. Signature formats, retry windows and success status codes remain per-provider gates in [Provider capability register](../CONNECTORS.md).

## Referenced from
[Interface contracts](../API.md) · [API conventions and transport bindings](README.md)
