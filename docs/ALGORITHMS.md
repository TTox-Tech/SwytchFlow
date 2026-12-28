# Algorithms and scale decisions

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Start with measurable simplicity
- Dependencies · adjacency lists and Kahn ordering take O(V+E). Reject cycles and show unresolved predecessors. A reverse traversal estimates critical path. Model revision rounds as new bounded instances.
- Calendar · half-open intervals, sort and merge in O(n log n), scan gaps in O(n). Recheck in the booking transaction. Resolve repeated or missing local times before accepting.
- Queue · an indexed ready-time range with a stable tie breaker targets O(log n+k) for k results. Verify plans on target data. Age long waits and consider deficit round robin only after evidence of starvation.
- Identity · normalize candidates within the workspace and block on contact evidence. Pairwise comparison in a block may reach O(b²). Bound common blocks and ask for another identifier.
- Retrieval · apply structured access and validity filters before lexical ranking. Compare mixed-script recall and memory before adding vector indexes. Amounts always use exact comparison.
- Media · sorted spans and prefix durations permit O(log n) seek after O(n) preprocessing on sorted input. Use rational ticks for variable frame rates. Stream content with bounded buffers.
- Reconciliation · join bounded batches on account, reference and currency in expected O(n+m). Use indexed staging for larger statements. An equal amount alone never identifies a transaction.

## Evidence
Test one CPU, 200k records, a shared contact block, interrupted media, a backlog of retries and two competing writers. Report p50, p95, p99, peak memory, oldest wait and query plans. [Verification strategy](TESTING.md) owns release proof. No benchmark result exists yet.

Research question · [R10 · Planning](research/R10.md)

Research question · [R22 · Scheduling](research/R22.md)

Research question · [R23 · Vector search](research/R23.md)

## Referenced from
[01 · Offline engagement](phases/P01.md) · [03 · Client acquisition](phases/P03.md) · [Low-level design](architecture/LLD.md) · [Case to API and research index](TRACEABILITY.md) · [R10 · Planning](research/R10.md) · [R22 · Scheduling](research/R22.md) · [R23 · Vector search](research/R23.md)
