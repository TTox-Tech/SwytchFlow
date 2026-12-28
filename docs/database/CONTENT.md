# Content · 12 tables

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

See [Database schema guide](README.md) for inherited keys, engines, nullability and scope. Business owner · [Creative production and rights](../MEDIA.md).

## objects

Only verified staged bytes may be promoted.

- Fields · digest digest · bytes count · storage_ref protected reference · format text · state text

- Unique (workspace_id, digest)

- Operation touchpoints · registerAsset [API 05 · Creative production](../api/OP05.md), stageSource [API 00 · Portable workspace](../api/OP00.md)

## assets

Positive denominator for media.

- Fields · object_id id → objects · project_id id → projects · source_id id → sources · timebase_num count? · timebase_den count?

- Index (workspace_id, project_id, object_id)

- Operation touchpoints · registerAsset [API 05 · Creative production](../api/OP05.md)

## rights

Scope checked at dispatch time.

- Fields · asset_id id → assets · channel text · territory text · valid_from instant · valid_until instant? · evidence_id id → sources

- Index (workspace_id, asset_id, channel, valid_until)

- Operation touchpoints · registerAsset [API 05 · Creative production](../api/OP05.md)

## artifacts

Stable deliverable identity.

- Fields · project_id id → projects · kind text · title text

- Index (workspace_id, project_id, kind)

- Operation touchpoints · saveArtifact [API 05 · Creative production](../api/OP05.md)

## artifact_versions

Immutable rendered version.

- Fields · artifact_id id → artifacts · edition count · object_id id → objects · parent_id id? → artifact_versions · digest digest

- Unique (workspace_id, artifact_id, edition)

- Operation touchpoints · saveArtifact [API 05 · Creative production](../api/OP05.md), createReviewGrant [API 04 · People and delivery](../api/OP04.md)

## segments

Only positive source ranges.

- Fields · version_id id → artifact_versions · asset_id id → assets · track count · position count · start_tick count · end_tick count

- Unique (workspace_id, version_id, track, position)

- Operation touchpoints · saveArtifact [API 05 · Creative production](../api/OP05.md)

## reviews

Scope invitation to reviewed bytes.

- Fields · version_id id → artifact_versions · party_id id → parties · expires_at instant · capability text

- Index (workspace_id, version_id, party_id)

- Operation touchpoints · reviewVersion [API 04 · People and delivery](../api/OP04.md), createReviewGrant [API 04 · People and delivery](../api/OP04.md)

## responses

Accept only current digest.

- Fields · review_id id → reviews · verdict text · digest digest · note protected reference? · tick count? · submitted_at instant

- Index (workspace_id, review_id, submitted_at)

- Operation touchpoints · reviewVersion [API 04 · People and delivery](../api/OP04.md)

## renders

A partial file never becomes the approved output.

- Fields · version_id id → artifact_versions · job_id id → jobs · preset text · output_id id? → objects

- Unique (workspace_id, job_id)

- Operation touchpoints · renderArtifact [API 05 · Creative production](../api/OP05.md)

## publications

Independent evidence per destination.

- Fields · version_id id → artifact_versions · account_id id → connections · operation_id id → operations · visibility text · schedule_at instant · state text

- Unique (workspace_id, operation_id)

- Operation touchpoints · enqueueAction [API 03 · Client acquisition](../api/OP03.md)

## exports

Export does not prove receipt.

- Fields · job_id id → jobs · purpose text · destination protected reference · manifest_id id? → objects · approved_by id → principals

- Unique (workspace_id, job_id)

- Operation touchpoints · exportManifest [API 01 · Offline engagement](../api/OP01.md)

## export_items

Manifest pins exact bytes.

- Fields · export_id id → exports · object_id id → objects · digest digest

- Unique (workspace_id, export_id, object_id)

- Operation touchpoints · exportManifest [API 01 · Offline engagement](../api/OP01.md)

## Referenced from
[API 00 · Portable workspace](../api/OP00.md) · [API 01 · Offline engagement](../api/OP01.md) · [API 03 · Client acquisition](../api/OP03.md) · [API 04 · People and delivery](../api/OP04.md) · [API 05 · Creative production](../api/OP05.md) · [Database schema guide](README.md)
