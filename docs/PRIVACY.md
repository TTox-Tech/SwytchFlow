# Data and communication lifecycle

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Classification
Public portfolio assets require explicit publication rights. Client materials, contact details, agreements and operational metadata are confidential. Audio, invoices and payment references require tighter access. Credentials are isolated secrets. Restrict each source by purpose, channel, owner, region and retention decision.

## Consent record
Store the subject, purpose, channel, language, notice version, evidence, granted time, expiry and withdrawal. Distinguish recordkeeping, transcription, outreach, portfolio use and public posting. Recheck immediately before dispatch. Revocation stops pending actions and future retrieval for that purpose. Provide a refusal path that preserves unrelated features.

## Retention and subject requests
Maintain a schedule by data class, jurisdiction, storage location and processor. Resolve legal holds and verified identity before exporting or restricting records. Scope search indexes, backups, diagnostic traces and derived outputs too. Masking is not erasure. If an applicable obligation cannot be fulfilled within the no-delete boundary, block collection and obtain a reviewed resolution before launch.

## Default minimization
No mandatory telemetry. Keep recordings off by default. Prefer redacted excerpts to full conversations. Do not include customer examples in public artifacts. [Open questions and release blockers](GAPS.md) owns legal and geographic readiness.

Research question · [R07 · Spoken identity](research/R07.md)

Research question · [R28 · Privacy](research/R28.md)

## Referenced from
[Documentation ownership and change control](DOCS.md) · [Quality requirements and release proof](NFR.md) · [00 · Portable workspace](phases/P00.md) · [07 · Financial operations](phases/P07.md) · [08 · Calls and reception](phases/P08.md) · [10 · Operations and exit](phases/P10.md) · [Cross-module impact register](BOUNDARIES.md) · [Acquisition and customer relationships](CRM.md) · [Threat model and safety case](THREAT-MODEL.md) · [Reliability, incidents and business exit](RECOVERY.md) · [Case to API and research index](TRACEABILITY.md) · [R07 · Spoken identity](research/R07.md) · [R28 · Privacy](research/R28.md)
