# Database schema guide

**SP01 implementation** · [Runtime and tables](../architecture/RUNTIME.md) · [Local operations](../DESKTOP.md) · [Evidence](../STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Provider decisions · [Provider checks and open decisions](../PROVIDER-CHECKS-09.md)
- Q11 · Meta · desired_status, observed_status, observed_at
- Q12 · Google Ads · customer_ref, campaign_ref, update_mask
- Q13 · Razorpay · merchant_ref, request_key, link_ref
- Q14 · Razorpay · payment_ref, captured_minor, currency, observed_at
- Q15 · Stripe · refund_ref, original_ref, reserved_minor, state
- Q16 · Whatsapp · message_ref, event_ref, observed_state
- Q17 · Sarvam ai · turn_ref, direction, segment_seq, final_flag
- Q18 · ElevenLabs · leg_ref, transfer_attempt, accepted_at
- Q19 · Twilio · source_leg, target_leg, bridge_state
- Q20 · Retell AI · call_ref, handoff_state, evidence_ref
- Q21 · Google Calendar · calendar_ref, zone, interval, checked_at
- Q22 · Slack · team_ref, channel_ref, checked_at
- Q23 · Instagram · container_ref, readiness, media_ref
- Q24 · PayPal · capture_ref, refund_ref, environment
- Q25 · YouTube · asset_revision, upload_ref, video_ref, visibility

[Proposed database changes and migration checks](PROPOSALS.md) · Proposed schema and migration rules

Customer management · [Customer management from inquiry to renewal](../crm/DESIGN.md) · [CRM workflows by mode](../crm/WORKFLOWS.md) · [SwytchDrive reference and adaptation](../crm/REFERENCE.md) · [Ten product name candidates](../crm/NAMES.md)

## How to read a table
Each table is defined once in a domain dictionary. Fields are logical design types, not executed SQL. A question mark indicates nullable. Every other column is required. Each table lists additional uniqueness and access paths. A repeated name under related operations indicates that both reads and writes may depend on the table. See the column register for the fully expanded shape.

- [Identity · 13 tables](IDENTITY.md) · membership, contacts, consent and identity.
- [Evidence · 8 tables](EVIDENCE.md) · document provenance, facts and import staging.
- [Commercial · 17 tables](COMMERCIAL.md) · projects, offers, work, time and communication.
- [Content · 12 tables](CONTENT.md) · media lineage, review, delivery and manifests.
- [Finance · 15 tables](FINANCE.md) · invoices, captures, refunds, allocations, journal and close.
- [Service · 15 tables](SERVICE.md) · calls, cases, orders, stock and suppliers.
- [Control · 24 tables](CONTROL.md) · governance, jobs, budgets, versioning and recovery.

## Key convention
The workspace root has primary key id. All other tables have composite primary key (workspace_id, id). workspace_id references workspaces.id. Every unique business key and secondary index is prefixed with workspace_id. A business reference such as payment_id resolves through (workspace_id, payment_id) to payments(workspace_id, id). Restrict physical deletion and key mutation. Optional references use a null object ID only. Cross-workspace references are invalid even if an ID exists elsewhere.

Every table has id, revision, created_at and updated_at. Start revision at 1 and increment on each mutable update with compare-and-swap. Append-only rows keep revision 1 and equal timestamps. Version numbers such as edition and sequence have independent business meanings. Never infer chronology from opaque IDs.

## Type mapping
- ID and protected reference · bounded opaque text in both stores. Reference values for external data are vault or protected-store handles. Generic subject handles require an application-checked resource kind and workspace registry entry. They are not plaintext secrets or unchecked SQL identifiers.
- Text and state · SQLite TEXT and PostgreSQL text. Use versioned allowed-value lists and reject unknown authority states. Amount currency is uppercase three-letter text checked against the approved currency profile.
- Count and minor · SQLite INTEGER and PostgreSQL bigint, nonnegative, maximum 999999999999999999 for minor units. Wire money uses decimal integer strings to avoid JavaScript precision loss. Negative effects use explicit side or direction. No floating-point monetary storage.
- Instant · UTC integer microseconds locally, timestamptz when hosted. Round-trip the stored precision and keep original zone independently where business meaning depends on local time.
- Boolean · checked 0 or 1 locally, boolean when hosted. Digest is fixed-width lowercase hexadecimal under the approved fingerprint format. Structured values use validated JSON text locally and jsonb when hosted. No authoritative amount, permission or foreign key lives only in JSON.

## Mutability and storage boundaries
Only projections, leases and working drafts permit routine replacement. Issued terms, reviewed versions, posting lines, evidence, attempts, receipts, audit records and usage observations preserve history. Corrections refer to the original. Policies and rates take effect as versions. Store large media outside the database. [Entity relationships and aggregate boundaries](RELATIONSHIPS.md) describes cardinalities. [Database evolution and parity](MIGRATIONS.md) governs format evolution.

## Limits of the design
The database inventory is logical. The index register lists proposed access paths, excluding primary keys. Nullable and conditional uniqueness needs the rules in [Database evolution and parity](MIGRATIONS.md). Identity references are scoped to one workspace. Operator bootstrap, authentication and opaque key material are held outside normal tenant tables. Audit and command records apply across mutations, even when an operation lists only its domain tables. Goods receipt entry and confidential request handling need additional contracts.

## Review S015 · SP10 · proposed amendment

Bind proposals to connection revision and intended effect. Store preference scope and expiration separately. Do not convert past decisions into default grants. [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](../research/FT015.md)

## Review S023 · SP15 · proposed amendment

Extend time_entries with work_kind (production, verification, repair, other, unknown) and billing_state (undecided, included, billable, waived). Backfill unknown and undecided. Keep approved historical invoices unchanged. [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](../research/FT023.md)

## Review S024 · SP15 · proposed amendment

Reuse time_entries and versioned commercial records. Store a scope comparison tag and report cutoff. Derive realized hourly amounts at read time. [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](../research/FT024.md)

## Review S037 · SP25 · proposed amendment

Keep source script, original span reference and optional confirmed alias in workspace scope. Do not make phonetic keys unique. [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](../research/FT037.md)

## Review S038 · SP25 · proposed amendment

Record language pair, whether supplied or inferred, script, model version, critical field type and confirmation status against a source revision. Keep evaluation labels separate from customer data. [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](../research/FT038.md)

## Review S044 · SP25 · proposed amendment

Record transformation revision, affected span and critical-field disagreement in evaluation evidence. Do not extend recording retention. [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](../research/FT044.md)

## Review S047 · SP26 · proposed amendment

Key turn observations by workspace, intake, generation and event sequence. Keep direction, relative times, outcome and correction reference. Represent a missed turn with null latency. No raw audio in metrics. [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md)

## Review S050 · SP26 · proposed amendment

Store event class, turn generation, stop timestamp and response outcome under a pseudonymous evaluation ID. No raw recording by default. [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](../research/FT050.md)

## Review S055 · SP25 · proposed amendment

Persist distinct states for caller claim, assurance, recording choice and handoff. Store a short-lived proof reference rather than a credential. [S055 · Telephony Voice Agent for Banking Services](../research/FT055.md)

## Review S079 · SP06 · proposed amendment

Key dependencies by workspace, revision and endpoint pair. Pin the source revision and receipt to each attempt. Preserve completed effects across plan revisions. [S079 · Autonomous Deep Agent](../research/FT079.md)

## Review S082 · SP06 · proposed amendment

Bind route proposals to task revision, allowed processing scope, cost ceiling and policy revision. Persist reason codes without prompt text. Keep estimates separate from actual usage. [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md)

## Review S086 · SP09 · proposed amendment

Store origin type, source revision, purpose, collection window and distinct contributor count. Exclude synthetic material from testimonial evidence. [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](../research/FT086.md)

## Review S089 · SP09 · proposed amendment

Key claim spans by draft revision and ordinal. Reference evidence revision, source path, unit, method and verification state. Mark dependent reviews stale on edits. [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](../research/FT089.md)

## Review S101 · SP08 · proposed amendment

Add optional page, normalized region, original label reference, parsing locale and review state to fact evidence. Validate coordinate bounds and keep the amount in minor units after confirmation. [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md)

## Review S104 · SP08 · proposed amendment

Scope regions and relation endpoints to one workspace and source revision. Store role, link review and extraction version separately from region confidence. [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md)

## Review S105 · SP08 · proposed amendment

Key occurrences by workspace, revision, field, page and token range. Store box precision, row group, ordinal and traversal exit reason. Validate start before end. [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](../research/FT105.md)

## Review S122 · SP13 · proposed amendment

Version allocation constraints, assigned arm, denominator, estimated charge, currency and measured outcome window. Link actual cost separately to reconciled receipts. [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](../research/FT122.md)

## Review S123 · SP13 · proposed amendment

Version scores by experiment, offer, model and calibration cohort. Keep evaluation window, arm counts and metric definition separate from attributed revenue. [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](../research/FT123.md)

## Review S126 · SP13 · proposed amendment

Add outcome_kind, horizon_days, assignment_revision, baseline_ref and simulation flag to experiment report metadata. Group by outcome before aggregation. [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](../research/FT126.md)

## Review S127 · SP13 · proposed amendment

campaign_members currently includes variant in uniqueness. For experiments propose experiment_assignments with workspace_id, experiment_id, subject_id, variant and assigned_at. Unique on the first three. Use one stable subject across audience imports. Reference the exact experiment arm with a workspace-scoped foreign key. Preserve delivery rows separately. Quarantine conflicting historical assignments before backfill. [S127 · CausalML: Python Package for Causal Machine Learning](../research/FT127.md)

## Review S130 · SP11 · proposed amendment

Use an optional score observation keyed by opportunity revision and policy revision. Store reason codes, timestamp and missing inputs. Unknown differs from zero. [S130 · Trust and Trustworthiness in Social Recommender Systems](../research/FT130.md)

## Review S134 · SP11 · proposed amendment

Key aggregate by workspace, window, source and queue version. Record eligible, shown and reviewed counts separately from conversion. Avoid raw activity histories when aggregates suffice. [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](../research/FT134.md)

## Review S159 · SP16 · proposed amendment

Key dependencies by draft revision, resource and field revision. Store both branch references and the resolution revision. Preserve history without overwriting signed commitments. [S159 · Semantic Conflict Model for Collaborative Data Structures](../research/FT159.md)

## Review S160 · SP16 · proposed amendment

Key batch receipt by workspace, access revision, stream and batch. Track expected authorized entries, predecessor, applied count and completion. Avoid exposing hidden record counts. [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](../research/FT160.md)

## Review S171 · SP09 · proposed amendment

Key derived entries by workspace, source revision and representation version. Record rebuild generation and access revision. Never use a vector as a customer identifier. [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md)

## Review S177 · SP09 · proposed amendment

Reference immutable source revision and chunk boundaries with representation version. One active confirmed value per scoped fact and validity interval. No transcript duplication in the index log. [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](../research/FT177.md)

## Review S181 · SP03 · proposed amendment

Order contact pairs by stable ID. Unique workspace, pair and source revisions. Append decision, reviewer, reason and superseded decision. Never cascade a link to permission or billing records. [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](../research/FT181.md)

## Review S183 · SP22 · proposed amendment

Link case events to the merchant, transaction, observation time, source and decision version. Store allegations and outcomes in separate fields. Exclude future outcomes from earlier review snapshots. [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md)

## Review S189 · SP22 · proposed amendment

Use workspace, payment reference, event time, outcome-known time, evaluation cutoff and rule revision. Index outcome-known time within workspace. Append corrections without rewriting historical evaluations. [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](../research/FT189.md)

## Review S191 · SP22 · proposed amendment

Version evaluation windows, cohort definition, threshold, counts and label maturity date. Preserve observed and sampled prevalence separately. [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](../research/FT191.md)

## Review S202 · SP14 · proposed amendment

memberships.revoked_at is too broad for one project. Propose access_grants.revoked_at nullable UTC and membership policy_revision nonnegative integer. Update the scoped grant and increment revision atomically. Index workspace, membership and project. Missing scope grants nothing. Invalidate cached projections by revision. [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](../research/FT202.md)

## Review S203 · SP14 · proposed amendment

Scope grant edges and memberships to a workspace. Preserve grant origin, valid interval, role revision and revocation sequence. Include access revision in cache keys. [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](../research/FT203.md)

## Review S205 · SP14 · proposed amendment

Separate policy revision and immutable effective result from observed-at, received-at, triage reason, evidence state and reviewer disposition. [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](../research/FT205.md)

## Review S206 · SP14 · proposed amendment

Keep workspace, project, principal, grant revision and inactive time with an audit reference. Bind the observed revision and decision reason to the attempt. [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](../research/FT206.md)

## Review S216 · SP16 · proposed amendment

Reuse draft_versions.parent_id, digest and actor_id. Save accepted changes as a child revision. Record a merge only for distinct parents. Do not persist examples as customer facts. [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](../research/FT216.md)

## Review S217 · SP16 · proposed amendment

Persist the selected presentation mode and resume cursor against principal and review revision. Do not persist raw audio or infer public location. [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](../research/FT217.md)

## Review S220 · SP16 · proposed amendment

Store explanation locale and source revision separately from the review decision. No inferred age or literacy field. Never copy private help text into the shared timeline by default. [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](../research/FT220.md)

## Review S221 · SP12 · proposed amendment

Keep channel-scoped command ID, menu revision, option position, consent event and redacted outcome. No global transcript pool. Separate unique customers from interaction counts. [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](../research/FT221.md)

## Review S222 · SP16 · proposed amendment

Bind presentation preferences to user and locale. Bind review to invitation and revision. Keep audio ephemeral by default. [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](../research/FT222.md)

## Review S232 · SP31 · proposed amendment

Scope trace edges by workspace, attempt and predecessor. Keep outcome class, observation time and receipt reference separate from raw customer payloads. [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](../research/FT232.md)

## Review S233 · SP25 · proposed amendment

Keep device-class measurements by model revision, precision, stage, cold or warm run, peak resident bytes and elapsed time. Exclude raw voice and machine identifiers. [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](../research/FT233.md)

## Review S267 · SP14 · proposed amendment

Link immutable assignment revision, proposed recipient, asset revisions, reason category, reviewer and grant reference. No raw private prompt in decision logs. [S267 · Task-Aware Delegation Cues for LLM Agents](../research/FT267.md)

## Review S268 · SP14 · proposed amendment

Bind acknowledgement to workspace, assignment, recipient and immutable brief revision. Store a reference to approved fields, never a second private transcript. [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](../research/FT268.md)

## Review S272 · SP14 · proposed amendment

Propose review_precedents with workspace, project, source_revision, author, rationale_ref, allowed_scope and superseded_at. Enforce scoped source references. No raw client copy in global search. [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](../research/FT272.md)

## Review S275 · SP18 · proposed amendment

Keep one state and revision per attempt with a lease generation, last sequence, cancel request and final artifact reference. Reject updates from an older lease. [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](../research/FT275.md)

## Review S280 · SP01 · proposed amendment

Reuse sample workspace scope. Keep evaluation records separate from live totals with scenario, revision, mode, outcome, rework minutes and reviewer decision. Do not rank employees. [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](../research/FT280.md)

## Review S295 · SP02 · proposed amendment

Propose operator_choices with workspace_id, principal_id, purpose, notice_version, choice, changed_at and revision. Unique by workspace, principal and purpose. Missing means unset. Never create a consents row from an operator preference. [S295 · Exploring the "Banality" of Deception in Generative AI](../research/FT295.md)

## Provider survey

Proposed catalog_observations key is snapshot, requested label, library, version and canonical ID. Track empty requests in catalog_queries. Bind connection_capabilities separately to reviewed account scope, policy revision and evidence expiry. Index aliases for lookup only. [Provider evidence and review routes](../PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](../REVIEW.md)

## Edition 10 · [Research and provider decisions](../REVIEW-10.md)
- P01 · HubSpot · contact_ref, search_scope
- P02 · Close CRM · connection_ref, external_id
- P03 · Google Calendar · generation, query_fingerprint, sync_ref
- P04 · Google Drive · drive_ref, page_ref, baseline_ref
- P05 · Dropbox · namespace, folder_ref, cursor_ref
- P06 · Slack · team_ref, channel_ref, root_ts, message_ts
- P07 · Telegram · bot_ref, update_id, next_offset
- P08 · zendesk · ticket_ref, comment_ref, visibility
- P09 · Front · conversation_ref, message_ref, occurred_at
- P10 · Buffer · profile_ref, queue_ref, scheduled_at
- P11 · Meta · campaign_ref, desired_state, effective_state
- P12 · PayPal · merchant_ref, dispute_ref, deadline_at
- P13 · Adyen · session_ref, payment_ref, capture_state
- P14 · Square Payments · merchant_ref, refund_ref, status
- P15 · Recurly · site_ref, invoice_ref, revision
- P16 · Google Analytics · property_ref, report_revision, row_offset
- P17 · WhatsApp · history_ref, outbound_ref, event_ref
- P18 · Instagram · container_ref, media_ref, status_code
- P19 · Sarvam ai · turn_ref, transport, final_seq
- P20 · X.com · account_ref, revision, post_ref

V10A / V10B · [Research and provider decisions](../REVIEW-10.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md) · Record playback generation, mark reference, clear request sequence and correction reference. A mark during a clear race leaves playback unknown.

## Companion files
[Manual and Agentic comparison](../CRM.md) · [CRM matrix](../crm/features.csv) · [Visual relationship maps](Maps.html) · [Expanded column register](columns.csv) · [Relationships](references.csv) · [Indexes](indexes.csv) · [421 design mappings](../platforms.csv) · [Study decisions](../research/full-text-map.csv) · [25 action checks](../provider-checks.csv)

## Referenced from
[Provider evidence and review routes](../PROVIDER-REVIEW.md) · [Proposed database changes and migration checks](PROPOSALS.md) · [Reading progress and sprint decisions](../REVIEW.md) · [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](../research/FT023.md) · [S127 · CausalML: Python Package for Causal Machine Learning](../research/FT127.md) · [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](../research/FT202.md) · [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](../research/FT216.md) · [S295 · Exploring the "Banality" of Deception in Generative AI](../research/FT295.md) · [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](../research/FT126.md) · [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](../research/FT272.md) · [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](../research/FT217.md) · [S130 · Trust and Trustworthiness in Social Recommender Systems](../research/FT130.md) · [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](../research/FT038.md) · [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](../research/FT024.md) · [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](../research/FT015.md) · [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](../research/FT221.md) · [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](../research/FT280.md) · [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md) · [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](../research/FT122.md) · [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](../research/FT037.md) · [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](../research/FT044.md) · [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](../research/FT050.md) · [S055 · Telephony Voice Agent for Banking Services](../research/FT055.md) · [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md) · [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](../research/FT123.md) · [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](../research/FT222.md) · [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md) · [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](../research/FT220.md) · [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](../research/FT181.md) · [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](../research/FT177.md) · [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](../research/FT089.md) · [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](../research/FT086.md) · [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](../research/FT105.md) · [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md) · [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](../research/FT203.md) · [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](../research/FT205.md) · [S267 · Task-Aware Delegation Cues for LLM Agents](../research/FT267.md) · [S079 · Autonomous Deep Agent](../research/FT079.md) · [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md) · [S159 · Semantic Conflict Model for Collaborative Data Structures](../research/FT159.md) · [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](../research/FT160.md) · [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](../research/FT191.md) · [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](../research/FT134.md) · [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](../research/FT275.md) · [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](../research/FT232.md) · [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](../research/FT233.md) · [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](../research/FT268.md) · [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](../research/FT206.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md) · [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](../research/FT189.md) · [SwytchFlow](../../README.md) · [SP01 · Local workspace](../sprints/SP01.md) · [SP02 · Import and recovery](../sprints/SP02.md) · [SP03 · Rates and contacts](../sprints/SP03.md) · [SP04 · Enquiry and availability](../sprints/SP04.md) · [SP05 · Quote and acceptance](../sprints/SP05.md) · [SP06 · Commitments and delivery](../sprints/SP06.md) · [SP07 · Offline closeout](../sprints/SP07.md) · [SP08 · Bilingual evidence intake](../sprints/SP08.md) · [SP09 · Source-backed proposals](../sprints/SP09.md) · [SP10 · Equivalent manual and agent flows](../sprints/SP10.md) · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [SP12 · First governed message](../sprints/SP12.md) · [SP13 · Retention and attribution](../sprints/SP13.md) · [SP14 · Scoped teams and hosting](../sprints/SP14.md) · [SP15 · Time, series and scope](../sprints/SP15.md) · [SP16 · Client review and continuity](../sprints/SP16.md) · [SP17 · Source to creative draft](../sprints/SP17.md) · [SP18 · Review and final export](../sprints/SP18.md) · [SP19 · Destination control](../sprints/SP19.md) · [SP20 · Community and repurposing](../sprints/SP20.md) · [SP21 · Invoices and collections](../sprints/SP21.md) · [SP22 · Refunds and disputes](../sprints/SP22.md) · [SP23 · Expenses and close](../sprints/SP23.md) · [SP24 · Forecast and accountant handoff](../sprints/SP24.md) · [SP25 · Voice notes and reception](../sprints/SP25.md) · [SP26 · Live call handoff](../sprints/SP26.md) · [SP27 · Support and renewal](../sprints/SP27.md) · [SP28 · Shop operations](../sprints/SP28.md) · [SP29 · Cross-profession validation](../sprints/SP29.md) · [SP30 · Operational cost and reporting](../sprints/SP30.md) · [SP31 · Incidents and disaster recovery](../sprints/SP31.md) · [SP32 · Exit and public release](../sprints/SP32.md) · [Low-level design](../architecture/LLD.md) · [Data dictionary and persistence](../DATA-MODEL.md) · [Technical design entry point](../architecture/INDEX.md) · [Entity relationships and aggregate boundaries](RELATIONSHIPS.md) · [Identity · 13 tables](IDENTITY.md) · [Evidence · 8 tables](EVIDENCE.md) · [Commercial · 17 tables](COMMERCIAL.md) · [Content · 12 tables](CONTENT.md) · [Finance · 15 tables](FINANCE.md) · [Service · 15 tables](SERVICE.md) · [Control · 24 tables](CONTROL.md) · [CRM · 25 tables](CRM.md)
