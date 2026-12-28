# Evidence · 8 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Evidence and memory](../MEMORY.md).

## sources

Scoped input with controlled provenance.

- Fields · kind text · object_id id? → objects · origin protected reference · collected_at instant · purpose text · retention_class text

- Index (workspace_id, purpose, collected_at)

- Operation touchpoints · extractFacts [API 02 · Assisted intake](../api/OP02.md), stageSource [API 00 · Portable workspace](../api/OP00.md)

## extractions

Repeatable extraction run.

- Fields · source_id id → sources · reader_version text · attempt count · state text · job_id id → jobs

- Unique (workspace_id, source_id, reader_version, attempt)

- Operation touchpoints · extractFacts [API 02 · Assisted intake](../api/OP02.md)

## observations

Candidate values never authorize changes.

- Fields · source_id id → sources · extraction_id id? → extractions · field text · span protected reference · original protected reference · candidate structured · language text

- Index (workspace_id, source_id, field)

- Operation touchpoints · extractFacts [API 02 · Assisted intake](../api/OP02.md), confirmFacts [API 01 · Offline engagement](../api/OP01.md), previewFacts [API 01 · Offline engagement](../api/OP01.md)

## fact_keys

Stable semantic identity including unit.

- Fields · party_id id → parties · name text · unit text

- Unique (workspace_id, party_id, name, unit)

- Operation touchpoints · confirmFacts [API 01 · Offline engagement](../api/OP01.md), previewFacts [API 01 · Offline engagement](../api/OP01.md)

## fact_versions

One open interval per key and no overlap.

- Fields · key_id id → fact_keys · observation_id id → observations · value structured · effective_from instant · effective_to instant? · confirmer_id id → principals · previous_id id? → fact_versions

- Unique (workspace_id, key_id, effective_from)

- Operation touchpoints · confirmFacts [API 01 · Offline engagement](../api/OP01.md), previewFacts [API 01 · Offline engagement](../api/OP01.md)

## rate_versions

Historical prices retained.

- Fields · brand_id id → brands · fact_id id? → fact_versions · label text · unit text · amount minor · currency currency · effective_from instant

- Index (workspace_id, brand_id, label, effective_from)

- Operation touchpoints · createRate [API 01 · Offline engagement](../api/OP01.md), draftQuote [API 01 · Offline engagement](../api/OP01.md)

## imports

No effects during preview.

- Fields · source_id id → sources · mapping_version text · preview_digest digest · state text

- Unique (workspace_id, source_id, mapping_version)

- Operation touchpoints · stageImport [API 00 · Portable workspace](../api/OP00.md), commitImport [API 00 · Portable workspace](../api/OP00.md)

## import_rows

Business key also deduplicates repeated source files.

- Fields · import_id id → imports · row_key text · fingerprint digest · outcome text · target protected reference?

- Unique (workspace_id, import_id, row_key)

- Operation touchpoints · stageImport [API 00 · Portable workspace](../api/OP00.md), commitImport [API 00 · Portable workspace](../api/OP00.md)

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [API 00 · Portable workspace](../api/OP00.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 02 · Assisted intake](../api/OP02.md) · [Database schema guide](README.md)
