# High-level design

**SP01 implementation** · [Runtime and tables](../architecture/RUNTIME.md) · [Local operations](../DESKTOP.md) · [Evidence](../STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Provider decisions · [Provider checks and open decisions](../PROVIDER-CHECKS-09.md)
- Q11 · Meta · Campaign write and delivery readback are separate
- Q12 · Google Ads · Bind the customer account and campaign together
- Q13 · Razorpay · Separate link creation from sending
- Q14 · Razorpay · Read payment evidence independently of invoice totals
- Q15 · Stripe · Refund lookup cannot authorize issuance
- Q16 · Whatsapp · Separate event lookup from trusted callback intake
- Q17 · Sarvam ai · Split recognition and synthesis transports
- Q18 · ElevenLabs · Call registration and human acceptance are different events
- Q19 · Twilio · Separate transport redirect from destination acceptance
- Q20 · Retell AI · Call details are read evidence only
- Q21 · Google Calendar · Availability and booking have separate authority
- Q22 · Slack · Resolve the conversation within the connected team
- Q23 · Instagram · Separate container readiness and published media
- Q24 · PayPal · Route by merchant and environment
- Q25 · YouTube · Separate transfer from release

Customer management · [Customer management from inquiry to renewal](../crm/DESIGN.md) · [CRM workflows by mode](../crm/WORKFLOWS.md) · [SwytchDrive reference and adaptation](../crm/REFERENCE.md) · [Ten product name candidates](../crm/NAMES.md)

## System context
The owner and collaborators operate a desktop or optional hosted workspace. A client receives a narrowly scoped review surface. External providers remain separate authorities for the facts they attest. The application owns agreements, approvals, records and reconciliation.

## Three blocks
1. Governance · Swytchcode mediates every outbound provider operation. Local enforcement adds constraints. A missing or denied method leaves an explicit manual path.
2. Interaction · the agent and manual form collect evidence and propose the same typed intent. Only a human can confer authority. The interface never owns business truth.
3. Execution · a deterministic Rust engine validates, persists, schedules and reconciles. Domain modules implement business rules without network dependencies.

## Deployment boundary
Start with one process and one local database. A separate worker handles risky media processing. Introduce the optional self-hosted service for incoming events, shared projects and reliable scheduling. A hosted workspace has one authoritative writer. Desktop clients may fork offline drafts, never execute stale hosted approvals. [Optional hosting and deployment](../DEPLOY-VM.md) defines authority transfer.

## Paths through the system
- Local · evidence → proposal → validated records → export → owner-reported outcome.
- Governed · proposal → preview → approval → durable queue → policy gate → receipt or unknown → reconciliation.
- Inbound · authenticated event → scoped inbox → object match → reviewed transition → projection → UI event.

See [Low-level design](LLD.md) for responsibilities and [Threat model and safety case](../THREAT-MODEL.md) for trust boundaries. Separate migration functionality retains its own types and regression requirements.

## Technical references
[HLD · context, trust zones and deployment](TOPOLOGY.md) · [LLD · execution sequences](SEQUENCES.md)

## Sprint 00 research decisions
See [Research review · what changed and what remains](../research/D0-REVIEW.md) for evidence limits. Each row below is a proposed design consequence.

- [X01 · Review without false confidence](../research/design/X01.md) · Keep a trusted approval surface outside the model and measure both user confidence and correctness.
- [X02 · Evidence before recall](../research/design/X02.md) · Separate the authoritative evidence store from temporary model context. Context reduction cannot discard contractual history.
- [X03 · Creative agency](../research/design/X03.md) · Treat generation as an interruptible proposal job. The user owns the editable branch.
- [X04 · Work that disappears from metrics](../research/design/X04.md) · Separate customer-visible commitments from internal time, calculation notes and staff permissions.
- [X05 · Voice under uncertainty](../research/design/X05.md) · Separate intake, permission, transcription, speaker context and authorized project lookup.
- [X06 · Authority across turns](../research/design/X06.md) · Use a deterministic policy check on the combined intended effect. Runtime permissions are independent of model preferences.
- [X07 · Money from imperfect documents](../research/design/X07.md) · Extraction is separated from typed calculation. Only confirmed data enters financial decisions.
- [X08 · Editing and correction history](../research/design/X08.md) · Keep review history versioned independently from media processing and scoring.
- [X09 · Attribution discipline](../research/design/X09.md) · Analytics consumes scoped snapshots and has no authority to initiate outreach.
- [X10 · Phase-aware recovery](../research/design/X10.md) · Use an outbox, attempts, verified receipts and a distinct reconciliation path. The worker cannot invent authority on restart.
- [X11 · Conflict boundaries](../research/design/X11.md) · Offline clients can fork drafts. One authoritative writer issues agreements and monetary mutations.
- [X12 · Measure before optimizing](../research/design/X12.md) · Isolate interactive, recovery and background budgets. Keep the baseline local and bounded.
- [X13 · Review flags and drift](../research/design/X13.md) · Risk observations are read-only inputs to a review queue. Reservation safety is enforced independently.
- [X14 · Informed delegation](../research/design/X14.md) · Maintain purpose-specific grants, independent caller consent and limited review sessions.
- [X15 · Visible adoption cost](../research/design/X15.md) · No required remote service on the offline path. Treat pricing as a separately verified capability.

## Review S015 · SP10 · proposed amendment

Separate scoped preference storage from action authority. A preference can prefill a draft but cannot sign off a new operation. [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](../research/FT015.md)

## Review S023 · SP15 · proposed amendment

Project time records supply effort reporting. Only separately approved billable allocations reach an invoice. [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](../research/FT023.md)

## Review S024 · SP15 · proposed amendment

Combine comparable scopes and currencies only. Separate work analytics from customer-facing documents. [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](../research/FT024.md)

## Review S037 · SP25 · proposed amendment

Separate phonetic search suggestions from canonical party resolution. [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](../research/FT037.md)

## Review S038 · SP25 · proposed amendment

Use a provider-independent transcription stage with text fallback. Keep transcript suggestion separate from confirmed business fact. Evaluate Sarvam and other candidates on the same authorized clips. [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](../research/FT038.md)

## Review S044 · SP25 · proposed amendment

Quality evaluation separates speech recognition, rescoring and field extraction. [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](../research/FT044.md)

## Review S047 · SP26 · proposed amendment

Separate caller input, outgoing playback and the current intake draft. Keep the manual draft accessible when remote streaming is unavailable. [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md)

## Review S050 · SP26 · proposed amendment

Separate speech playback control, dialogue state and business action authority. Invalidate queued speech once the caller takes the turn. [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](../research/FT050.md)

## Review S055 · SP25 · proposed amendment

Keep call transport separate from identity proof. Require an authenticated private review surface for sensitive work. [S055 · Telephony Voice Agent for Banking Services](../research/FT055.md)

## Review S079 · SP06 · proposed amendment

Keep the plan versioned and acyclic. Both modes operate on the same commitments. Only the governed executor may act on an approved revision. [S079 · Autonomous Deep Agent](../research/FT079.md)

## Review S082 · SP06 · proposed amendment

Separate intent interpretation from permitted processing location and from action authorization. An alternative model cannot inherit permission to export context. [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md)

## Review S086 · SP09 · proposed amendment

Isolate exploratory material from client evidence and consent. Recheck reuse permission for every proposal revision. [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](../research/FT086.md)

## Review S089 · SP09 · proposed amendment

Store claim evidence independently of prose and its search index. Reconstruct draft explanations from authorized originals after restart. [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](../research/FT089.md)

## Review S101 · SP08 · proposed amendment

Separate image recognition, candidate interpretation, human confirmation and ledger reconciliation. An OCR failure preserves the manual path. [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md)

## Review S104 · SP08 · proposed amendment

Keep region detection separate from semantic links in U021. Retain original evidence under the same access rules as the document. [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md)

## Review S105 · SP08 · proposed amendment

Preserve repeated spans before grouping into rows. Keep semantic links from [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md) separate from geometric estimates. [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](../research/FT105.md)

## Review S122 · SP13 · proposed amendment

Use an offline candidate allocator after consent and eligibility rules. Keep budget and suppression enforcement independent from ranking. [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](../research/FT122.md)

## Review S123 · SP13 · proposed amendment

Separate offline scoring from randomized measurement and approved dispatch. Preserve no-contact eligibility independently of ranking. [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](../research/FT123.md)

## Review S126 · SP13 · proposed amendment

Isolate offline ranking experiments from ad spending. Bind a report to its declared outcome and cohort snapshot. [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](../research/FT126.md)

## Review S127 · SP13 · proposed amendment

Reporting reads frozen assignments and reconciled outcomes independently of delivery. No write path from a report to campaign dispatch. [S127 · CausalML: Python Package for Causal Machine Learning](../research/FT127.md)

## Review S130 · SP11 · proposed amendment

Keep eligibility and access control ahead of scoring. Do not use prior clicks as ground truth for lead quality. [S130 · Trust and Trustworthiness in Social Recommender Systems](../research/FT130.md)

## Review S134 · SP11 · proposed amendment

Separate queue exposure, human review, outreach eligibility and outcomes. Keep coverage reports independent of messaging permissions. [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](../research/FT134.md)

## Review S159 · SP16 · proposed amendment

Track facts read by a plan separately from fields written by an edit. Require a fresh authoritative revision for a resolved draft. [S159 · Semantic Conflict Model for Collaborative Data Structures](../research/FT159.md)

## Review S160 · SP16 · proposed amendment

Use the authoritative service to prepare an authorized projection for each membership revision. Do not require peer meshes or global metadata replication. [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](../research/FT160.md)

## Review S171 · SP09 · proposed amendment

Keep current authorized records authoritative. Start with exact lookup. Introduce an optional rebuildable index only after measured need. [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md)

## Review S177 · SP09 · proposed amendment

Separate authoritative business rows, optional conversation context and rebuildable search. See [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md). Keep deployment independent of a cloud vector store. [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](../research/FT177.md)

## Review S181 · SP03 · proposed amendment

Limit comparisons to visible records in one workspace. Separate candidate generation from human identity resolution. Keep original external references intact. [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](../research/FT181.md)

## Review S183 · SP22 · proposed amendment

Keep case prioritization apart from provider decisions, accounting holds and payment authority. See P12 in [Research and provider decisions](../REVIEW-10.md). [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md)

## Review S189 · SP22 · proposed amendment

Keep historical evaluation separate from payment execution. Compare a simple rule against proposed scoring on the same dated cohorts before considering a model. [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](../research/FT189.md)

## Review S191 · SP22 · proposed amendment

Use an offline evaluation report isolated from operational authority. Keep the natural case prevalence in evaluation. See [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md). [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](../research/FT191.md)

## Review S202 · SP14 · proposed amendment

The Rust authorization boundary serves manual views, agent context, exports and workers. Resolve scope before querying. Recheck before serialization and external dispatch. [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](../research/FT202.md)

## Review S203 · SP14 · proposed amendment

Resolve effective grants for a workspace, action, field and resource in one service shared by both modes. Require a current authorization decision before export or dispatch. [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](../research/FT203.md)

## Review S205 · SP14 · proposed amendment

Keep review ordering downstream of the deterministic policy decision. No score can grant or restore access. [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](../research/FT205.md)

## Review S206 · SP14 · proposed amendment

Keep the Rust permission check deterministic and independent of model output. Require local permission and the Swytchcode policy at dispatch. Produce explanations from allowed reason codes. [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](../research/FT206.md)

## Review S216 · SP16 · proposed amendment

Separate the stored draft from the suggestion surface. Manual editing needs no conversation. Optional suggestions reference the same source revision. [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](../research/FT216.md)

## Review S217 · SP16 · proposed amendment

Route output through an explicit privacy setting separate from microphone permission. Reuse the same review revision on voice and text surfaces. [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](../research/FT217.md)

## Review S220 · SP16 · proposed amendment

Keep authoritative terms and decision controls outside optional explanations. Provide equivalent keyboard access when help is unavailable. [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](../research/FT220.md)

## Review S221 · SP12 · proposed amendment

Separate business inbox actions from conversational recommendations. Resolve deterministic consent commands before any model work. Use authenticated review for binding decisions. [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](../research/FT221.md)

## Review S222 · SP16 · proposed amendment

Render an authorized project revision for both modes. Voice availability and invitation validity are independent. [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](../research/FT222.md)

## Review S232 · SP31 · proposed amendment

Represent logical dependencies among approval, dispatch, acknowledgement and reconciliation using opaque IDs. Confine failure simulation to isolated fake connectors. [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](../research/FT232.md)

## Review S233 · SP25 · proposed amendment

Measure audio decoding, transcription and optional text summarization separately. Treat local capability as task and device specific. See [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md). [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](../research/FT233.md)

## Review S267 · SP14 · proposed amendment

Separate a suggested assignment from the grant service. Require the same review for manual and agentic delegation regardless of past preferences. [S267 · Task-Aware Delegation Cues for LLM Agents](../research/FT267.md)

## Review S268 · SP14 · proposed amendment

Project a permission-filtered handoff from the same task revision for manual and agent-assisted work. The owner controls disclosure. [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](../research/FT268.md)

## Review S272 · SP14 · proposed amendment

Keep reusable decisions separate from chat history. Authorize both the source and the destination before retrieval. [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](../research/FT272.md)

## Review S275 · SP18 · proposed amendment

One coordinator owns export transitions. Bound work and progress queues. Keep cancellation independent of progress delivery. [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](../research/FT275.md)

## Review S280 · SP01 · proposed amendment

Isolate rehearsal with synthetic inputs and a fake execution boundary. Compare the same case in both modes before permitting a connector pilot. [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](../research/FT280.md)

## Review S295 · SP02 · proposed amendment

The trusted settings surface owns choices. Conversation text cannot grant access. Separate operator preferences from customer consent. [S295 · Exploring the "Banality" of Deception in Generative AI](../research/FT295.md)

## Provider survey

Isolate discovery records from runtime authority. A registry response never modifies the execution allowlist. [Provider evidence and review routes](../PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](../REVIEW.md)

## Edition 10 · [Research and provider decisions](../REVIEW-10.md)
- P01 · HubSpot · Separate remote search from identity resolution
- P02 · Close CRM · Keep lookup separate from discovery
- P03 · Google Calendar · Read into a new calendar snapshot
- P04 · Google Drive · Separate page progress from the next change baseline
- P05 · Dropbox · Keep signature services separate from file storage
- P06 · Slack · Scope thread history to the authorized conversation
- P07 · Telegram · Persist inbound updates before confirmation
- P08 · zendesk · Separate internal and client projections
- P09 · Front · Separate source ordering from display
- P10 · Buffer · Keep queue and schedule observations separate
- P11 · Meta · Separate requested and effective campaign state
- P12 · PayPal · Keep case evidence apart from submission
- P13 · Adyen · Separate session from payment evidence
- P14 · Square Payments · Keep terminal actions and refund records separate
- P15 · Recurly · Keep external documents separate from the seller sequence
- P16 · Google Analytics · Separate aggregate reporting from attributed sales
- P17 · WhatsApp · Keep history events separate from outbound confirmation
- P18 · Instagram · Separate container readiness from published media
- P19 · Sarvam ai · Separate batch transcription from live input
- P20 · X.com · Keep public posting distinct from direct messaging

V10A / V10B · [Research and provider decisions](../REVIEW-10.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md) · Require governed bidirectional playback control and correction events separately. Otherwise use manual intake.

## Companion files
[Manual and Agentic comparison](../CRM.md) · [CRM matrix](../crm/features.csv) · [421 design mappings](../platforms.csv) · [Study decisions](../research/full-text-map.csv) · [25 action checks](../provider-checks.csv)

## Referenced from
[Provider evidence and review routes](../PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](../REVIEW.md) · [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](../research/FT023.md) · [S127 · CausalML: Python Package for Causal Machine Learning](../research/FT127.md) · [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](../research/FT202.md) · [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](../research/FT216.md) · [S295 · Exploring the "Banality" of Deception in Generative AI](../research/FT295.md) · [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](../research/FT126.md) · [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](../research/FT272.md) · [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](../research/FT217.md) · [S130 · Trust and Trustworthiness in Social Recommender Systems](../research/FT130.md) · [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](../research/FT038.md) · [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](../research/FT024.md) · [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](../research/FT015.md) · [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](../research/FT221.md) · [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](../research/FT280.md) · [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md) · [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](../research/FT122.md) · [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](../research/FT037.md) · [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](../research/FT044.md) · [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](../research/FT050.md) · [S055 · Telephony Voice Agent for Banking Services](../research/FT055.md) · [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md) · [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](../research/FT123.md) · [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](../research/FT222.md) · [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md) · [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](../research/FT220.md) · [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](../research/FT181.md) · [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](../research/FT177.md) · [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](../research/FT089.md) · [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](../research/FT086.md) · [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](../research/FT105.md) · [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md) · [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](../research/FT203.md) · [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](../research/FT205.md) · [S267 · Task-Aware Delegation Cues for LLM Agents](../research/FT267.md) · [S079 · Autonomous Deep Agent](../research/FT079.md) · [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md) · [S159 · Semantic Conflict Model for Collaborative Data Structures](../research/FT159.md) · [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](../research/FT160.md) · [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](../research/FT191.md) · [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](../research/FT134.md) · [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](../research/FT275.md) · [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](../research/FT232.md) · [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](../research/FT233.md) · [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](../research/FT268.md) · [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](../research/FT206.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md) · [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](../research/FT189.md) · [X01 · Review without false confidence](../research/design/X01.md) · [X02 · Evidence before recall](../research/design/X02.md) · [X03 · Creative agency](../research/design/X03.md) · [X04 · Work that disappears from metrics](../research/design/X04.md) · [X05 · Voice under uncertainty](../research/design/X05.md) · [X06 · Authority across turns](../research/design/X06.md) · [X07 · Money from imperfect documents](../research/design/X07.md) · [X08 · Editing and correction history](../research/design/X08.md) · [X09 · Attribution discipline](../research/design/X09.md) · [X10 · Phase-aware recovery](../research/design/X10.md) · [X11 · Conflict boundaries](../research/design/X11.md) · [X12 · Measure before optimizing](../research/design/X12.md) · [X13 · Review flags and drift](../research/design/X13.md) · [X14 · Informed delegation](../research/design/X14.md) · [X15 · Visible adoption cost](../research/design/X15.md) · [SwytchFlow](../../README.md) · [SwytchDrive reference coverage](../COVERAGE.md) · [Decision log](../DECISIONS.md)
