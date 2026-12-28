# Cost and quota control

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Owner view
Separate application price, actual supplier invoice, observed usage, reserved spend and estimated future cost. Show provider, billing unit, region, plan, account owner, reset timezone, observation date and confidence. A missing price is unknown. Keep usage for calls, message categories, inference, storage, egress, telephony, payment fees and hosting distinct.

## Example budget
For a hypothetical 1,000-execution allowance, 30 projects using 18 executions each plus 120 synchronizations and 60 safe retries consume 720. The remainder is 280 before new commitments. This is a workload scenario, not a current rate guarantee. Verify [Swytchcode pricing](https://www.swytchcode.com/pricing), [Sarvam pricing](https://www.sarvam.ai/api-pricing) and [ElevenLabs pricing](https://elevenlabs.io/pricing/agents) before a live trial.

Reserve a conservative maximum before chargeable dispatch, including lookup and recovery. Prevent concurrent overspend with atomic reservations. Keep uncertain costs reserved. Attribute provider statements separately from estimates. If quota is exhausted, pause new paid steps, preserve reconciliation tasks and offer manual processing. Never change provider, audience or privacy terms silently.

## Efficiency
Reuse an authorized result only inside its permitted freshness interval and scope. Avoid idle polling. Count cache hits separately from billable operations. Batch only compatible requests with matching authority. Calculate cost per accepted outcome including retries, review time and failed attempts. See [Measurement dictionary](METRICS.md).

Research question · [R32 · Routing cost](research/R32.md)

## Referenced from
