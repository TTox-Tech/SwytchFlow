# Low-level design

**SP01 implementation** · [Runtime and tables](../architecture/RUNTIME.md) · [Local operations](../DESKTOP.md) · [Evidence](../STATE.md)

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

## Provider decisions · [Provider checks and open decisions](../PROVIDER-CHECKS-09.md)
- Q11 · Meta · Require a status-only field mask and authoritative reread
- Q12 · Google Ads · Reject a Search Ads 360 method for Google Ads
- Q13 · Razorpay · Reconcile a lost acknowledgement before retry
- Q14 · Razorpay · Match currency, amount, merchant and payment reference
- Q15 · Stripe · Apply terminal evidence once after matching the original payment
- Q16 · Whatsapp · Deduplicate receipts and quarantine conflicting terminal states
- Q17 · Sarvam ai · Require interim and final transcript support before live use
- Q18 · ElevenLabs · Keep the original call until acceptance or approved fallback
- Q19 · Twilio · Correlate both call legs before declaring success
- Q20 · Retell AI · Reject a detail lookup as a transfer command
- Q21 · Google Calendar · Recheck busy intervals with buffers and local timezone
- Q22 · Slack · Recheck membership and target identity before dispatch
- Q23 · Instagram · Require container-specific status evidence before publishing
- Q24 · PayPal · Confirm refund ID belongs to the expected capture
- Q25 · YouTube · Reconcile interrupted uploads before starting another

[Proposed database changes and migration checks](../database/PROPOSALS.md) · Proposed schema and migration rules

Customer management · [Customer management from inquiry to renewal](../crm/DESIGN.md) · [CRM workflows by mode](../crm/WORKFLOWS.md) · [SwytchDrive reference and adaptation](../crm/REFERENCE.md) · [Ten product name candidates](../crm/NAMES.md)

## Module contracts
- Domain · typed workspace references, versioned immutable values, money, time and pure transition checks. Inject time and identity for tests.
- Store · scoped transactions, uniqueness, history, projections, snapshots and migrations. Provide no unrestricted tenant query surface to normal handlers.
- Planner · resolve references, compute dependency order, compare old and new effects and return a bounded preview.
- Runner · claims, attempt records, cancellation, budgets and fencing. Persist intent before crossing a process boundary.
- Gateway · validated method definitions and policy receipts. Reject unknown capabilities. Never accept free-form provider URLs.
- Desktop · thin Tauri commands, progress events and accessible rendering. Blocking work belongs on bounded workers. UI restarts resynchronize with a snapshot.
- Hosted ingress · verify callbacks, deduplicate, enqueue and acknowledge. No business mutation before verification.

## Write sequence
In one scoped transaction verify the expected revision, validate command identity, reserve scarce resources and append an intent plus outbox item. Commit before emitting an event. Claim by due time with a lease generation, persist dispatch status and release locks. Recheck authorization. Execute once through the gate. In another transaction match the generation, write receipt and release or consume reservations. An interrupted outcome is unknown until [Reliability, incidents and business exit](../RECOVERY.md) resolves it.

## Cancellation and scheduling
Use bounded queues and independent pools for interactive work and long media. Jobs expose stage, completed and unknown totals, cancellation eligibility, progress, blocker and next recovery step. Never hold a database transaction across a network wait. [Algorithms and scale decisions](../ALGORITHMS.md) owns complexity and scaling decisions.

Research question · [R36 · Rust concurrency](../research/R36.md)

## Technical references
[Transaction boundaries and race tests](../database/TRANSACTIONS.md) · [Database schema guide](../database/README.md) · [Operation directory](../api/OPERATIONS.md)

## Sprint 00 research decisions
See [Research review · what changed and what remains](../research/D0-REVIEW.md) for evidence limits. Each row below is a proposed design consequence.

- [X01 · Review without false confidence](../research/design/X01.md) · Generate a typed effect preview from current data. Explanations cannot change its digest or hide an affected field.
- [X02 · Evidence before recall](../research/design/X02.md) · Resolve scope and validity before search, emit competing sources and require an unchanged fact-review digest. Leave an ambiguous source unresolved.
- [X03 · Creative agency](../research/design/X03.md) · Write suggestions to a fork. Apply by explicit action against an expected version. Expired results remain reviewable, never auto-applied.
- [X04 · Work that disappears from metrics](../research/design/X04.md) · Record corrections as linked entries with actor, reason and effective date. Display the denominator behind each labor measure.
- [X05 · Voice under uncertainty](../research/design/X05.md) · Keep language tags, tentative fields, interruption time and confirmation evidence distinct. Halt playback and require re-verification after a speaker change.
- [X06 · Authority across turns](../research/design/X06.md) · Re-resolve the policy revision, account and actor at dispatch. Retain redacted synthetic tool traces for reproducible trials.
- [X07 · Money from imperfect documents](../research/design/X07.md) · Use checked currency-specific minor units. Retain source line and total separately. Refuse mismatched totals or mixed currency and preserve incomplete drafts.
- [X08 · Editing and correction history](../research/design/X08.md) · Pin comparison clip duration, tie handling, source timebase and artifact digest. Keep comments attached to the original edition.
- [X09 · Attribution discipline](../research/design/X09.md) · Version each measurement definition. Separate cohort membership from outcome. Return an incomplete indicator when exclusions are unresolved.
- [X10 · Phase-aware recovery](../research/design/X10.md) · Before commitment a request may be retried. After acceptance with a missing reply preserve the same operation and hold. After receipt commit return the recorded result.
- [X11 · Conflict boundaries](../research/design/X11.md) · Use expected revisions, two-parent resolution and a fenced writer epoch. Explicit acceptance creates the successor.
- [X12 · Measure before optimizing](../research/design/X12.md) · Benchmark small batches, sorted candidate blocks and scoped lexical retrieval before adding infrastructure. Track accuracy alongside peak memory.
- [X13 · Review flags and drift](../research/design/X13.md) · Record evaluation period, false alarm and disposition. Lock payment rows and recheck available capacity separately from risk signals.
- [X14 · Informed delegation](../research/design/X14.md) · Check membership and object scope on reads as well as writes. Revoke pending work and require fresh approval for reassignment.
- [X15 · Visible adoption cost](../research/design/X15.md) · Represent unknown price separately from zero. Block new chargeable work until owner limits and terms are known.

## Review S015 · SP10 · proposed amendment

On account failure, stop and show the unmet constraint. An alternate account creates a new revision, cost review and decision. Compare receipt to requested criteria before marking success. [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](../research/FT015.md)

## Review S023 · SP15 · proposed amendment

logTime accepts an optional work category and separate billing decision. Summarize accepted non-overlapping intervals per worker. Hold overlaps for review. Never convert an unknown category into zero effort. [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](../research/FT023.md)

## Review S024 · SP15 · proposed amendment

Match accepted quote revision and project. Exclude unrelated costs, show completeness, include unpaid rework and display unknown when effort is missing. [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](../research/FT024.md)

## Review S037 · SP25 · proposed amendment

Present permitted alternatives when two spellings match. Never write an alias until the operator confirms the party and version. [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](../research/FT037.md)

## Review S038 · SP25 · proposed amendment

Preserve original script. Normalize transliterations only for comparison. If numeral, unit or language routing conflicts, return an unresolved fact, never an executable instruction. [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](../research/FT038.md)

## Review S044 · SP25 · proposed amendment

If refinement changes quantity, unit or negation, return both candidate spans for explicit resolution. Never infer a positive instruction from a missing word. [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](../research/FT044.md)

## Review S047 · SP26 · proposed amendment

On interruption suspend outgoing playback, invalidate queued frames from the old generation and mark uncertain text. Reconcile any correction before proposing a new date. A stale event cannot complete the proposal. [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md)

## Review S050 · SP26 · proposed amendment

On interruption stop playback, advance turn generation and ignore older output. Distinguish a repeat request from rejection. Do not resume a stale payment prompt. [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](../research/FT050.md)

## Review S055 · SP25 · proposed amendment

Shared-number match is only a hint. Withhold customer details, block sensitive actions and offer generic assistance. Handoff failure cannot initiate voicemail recording without consent. [S055 · Telephony Voice Agent for Banking Services](../research/FT055.md)

## Review S079 · SP06 · proposed amendment

Validate edges with a topological pass. Mark reachable dependents stale in linear time over affected nodes and edges. Stop dispatch on a revision mismatch. Reconcile in-flight receipts before resume. [S079 · Autonomous Deep Agent](../research/FT079.md)

## Review S082 · SP06 · proposed amendment

Check workspace and project restrictions, data class and remaining budget before selection. If the only available route violates any constraint, keep the draft local and require review. [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md)

## Review S086 · SP09 · proposed amendment

Bind a quotation to the authorized span, person and context. If evidence covers only one respondent, block segment-wide claims and draft a clarification. [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](../research/FT086.md)

## Review S089 · SP09 · proposed amendment

Check every number against its source value, units and revision. Count unsupported claims even when surrounded by correct citations. Hold affected proposals for review. [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](../research/FT089.md)

## Review S101 · SP08 · proposed amendment

If tax, subtotal and payment total compete, preserve all candidates. Reject ambiguous decimal conventions and conflicting currency. Recheck the source revision when confirming. [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md)

## Review S104 · SP08 · proposed amendment

extractFacts returns page, box, label role and linked value. Orphan amounts stay unresolved. An edit invalidates dependent proposals. See [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md). [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md)

## Review S105 · SP08 · proposed amendment

Stop traversal on repeated span identity or a bounded page limit. Flag cycles for inspection. Equal amounts in different positions remain distinct. [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](../research/FT105.md)

## Review S122 · SP13 · proposed amendment

Require one assignment per subject including control. Recheck caps and opt-outs before dispatch. Never trade a hard limit against predicted revenue. Suppression does not authorize a replacement recipient. [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](../research/FT122.md)

## Review S123 · SP13 · proposed amendment

Freeze eligibility and assignment before observing outcomes. Flag zero score variance, missing controls or unstable calibration. Never switch arms on a refresh. [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](../research/FT123.md)

## Review S126 · SP13 · proposed amendment

Reject a comparison when outcome definitions or evaluation windows differ. Link any simulated result to the random baseline and suppress automated allocation. [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](../research/FT126.md)

## Review S127 · SP13 · proposed amendment

getReport groups by assignment, including undelivered recipients. Deduplicate outcome events by source and event ID. Count at most one conversion per assigned unit in the declared window. Return unavailable for an empty arm. [S127 · CausalML: Python Package for Causal Machine Learning](../research/FT127.md)

## Review S130 · SP11 · proposed amendment

A new opportunity with no score appears in the unranked group and the time view. Break equal timestamps with a stable ID. Compare eligible ID sets across views. [S130 · Trust and Trustworthiness in Social Recommender Systems](../research/FT130.md)

## Review S134 · SP11 · proposed amendment

Count distinct eligible leads shown and reviewed per source over a fixed interval. Show missing source separately. Preserve manual sorting and never send to improve coverage. [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](../research/FT134.md)

## Review S159 · SP16 · proposed amendment

Compare base, current and proposed values plus declared dependencies. A changed premise blocks automatic integration. A second intervening edit reopens review. [S159 · Semantic Conflict Model for Collaborative Data Structures](../research/FT159.md)

## Review S160 · SP16 · proposed amendment

Commit the scoped batch and checkpoint together. Missing authorized prerequisites block promotion. On permission change start a new scoped snapshot and reject delayed prior batches. [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](../research/FT160.md)

## Review S171 · SP09 · proposed amendment

Filter workspace, project, access and expiry before ranking. Recheck source revision before rendering. On mismatch fall back to authorized exact lookup. [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md)

## Review S177 · SP09 · proposed amendment

Confirm the workspace, access revision, original span and effective date before assembling context. Conflicting sources return a question. A retrieved note cannot override a posted amount. [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](../research/FT177.md)

## Review S181 · SP03 · proposed amendment

Index exact normalized fields first. Bound comparisons within each block. Never infer A equals C from two partial matches. Preserve separate opt-outs and company roles. [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](../research/FT181.md)

## Review S183 · SP22 · proposed amendment

Prioritize approaching deadlines deterministically. Treat a complaint as an allegation. Distinguish verified outcomes, incomplete evidence and reviewer corrections. [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md)

## Review S189 · SP22 · proposed amendment

For each replay cut, include only outcomes known then. Measure later outcomes on a separate pass. Report pending counts, false alerts per reviewed payment and precision at fixed review capacity. [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](../research/FT189.md)

## Review S191 · SP22 · proposed amendment

Report true and false positives and negatives for adjudicated cases, unresolved count, precision, recall and review volume at a declared threshold. Missing denominators stay unknown. [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](../research/FT191.md)

## Review S202 · SP14 · proposed amendment

Resolve principal from session. Intersect active membership, project, field and purpose. Deny unknown fields before computing counts. On a stale revision discard cached projections and re-evaluate. After an ambiguous external send reconcile before retry. [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](../research/FT202.md)

## Review S203 · SP14 · proposed amendment

Check filter, sort, aggregate and result fields. Recompute surviving grants on revocation. A project grant never expands to its parent workspace. Reject cycles in inherited roles. [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](../research/FT203.md)

## Review S205 · SP14 · proposed amendment

Record late evidence as a new observation. Missing context appears unknown. Reorder the queue without mutating the grant or its original decision. [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](../research/FT205.md)

## Review S206 · SP14 · proposed amendment

On revokeMembership advance the scoped grant revision atomically. Compare it before dispatch and reload current rights. Fail closed on unknown state. Route already dispatched work to reconciliation. [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](../research/FT206.md)

## Review S216 · SP16 · proposed amendment

reviewVersion records feedback only. A permitted editor compares the base digest before applying a suggestion. Stale suggestions reopen comparison. Applying a change cannot publish or invite anyone. [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](../research/FT216.md)

## Review S217 · SP16 · proposed amendment

Before speaking, classify the response. For restricted detail, announce only that review is available. If the screen is unavailable, pause or use the chosen accessible private channel. [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](../research/FT217.md)

## Review S220 · SP16 · proposed amendment

Bind explanations to the current revision. Suppress conflicting figures and show the source field. A help request creates no decision and grants no new access. [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](../research/FT220.md)

## Review S221 · SP12 · proposed amendment

Treat an unambiguous typed stop and its matching button identically. Reject expired button payloads for approvals. Preserve withdrawal even when the menu version has changed. A quick reply never approves spend. [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](../research/FT221.md)

## Review S222 · SP16 · proposed amendment

Revalidate access before each readback. Repeat units, currency and time horizon. Return to text if language support is uncertain. Spoken confirmation cannot accept a quote. [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](../research/FT222.md)

## Review S232 · SP31 · proposed amendment

Replay delay and lost-reply scenarios at named boundaries. Use recorded predecessors to order events. A timeout after dispatch enters reconciliation. Recovery never implicitly grants a new approval. [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](../research/FT232.md)

## Review S233 · SP25 · proposed amendment

Check available headroom and remaining duration before starting. Save completed segments and stop cleanly under pressure. Never upload audio to compensate for local capacity. [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](../research/FT233.md)

## Review S267 · SP14 · proposed amendment

Changing the role, assignee or attachments produces a new access preview. Unresolved scope prompts one clarification. Never add another recipient automatically. [S267 · Task-Aware Delegation Cues for LLM Agents](../research/FT267.md)

## Review S268 · SP14 · proposed amendment

Compare acknowledged and current brief revisions before accepting a delivery. Show an accessible summary of permitted changes and ask for acknowledgement again if material scope changed. [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](../research/FT268.md)

## Review S272 · SP14 · proposed amendment

An invitation grants only its stated scope. On retrieval check active membership, original revision and reuse scope. A revoked reviewer cannot recover text through search suggestions. [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](../research/FT272.md)

## Review S275 · SP18 · proposed amendment

Release locks before waiting or joining. Continue draining worker replies during shutdown. Commit completion only for the current attempt with a verified artifact. Ignore late progress for terminal attempts. [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](../research/FT275.md)

## Review S280 · SP01 · proposed amendment

Require owner, allowed effect, forbidden actions and escalation destination. A high suitability score cannot bypass missing policy, permission or verification. Include correction work when comparing elapsed effort. [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](../research/FT280.md)

## Review S295 · SP02 · proposed amendment

Read the saved choice by principal, purpose and notice before showing a prompt. Closing leaves unset. A decline suppresses proactive repeats for that purpose across notice changes. Changed terms invalidate grants. recordConsent requires independent customer evidence. [S295 · Exploring the "Banality" of Deception in Generative AI](../research/FT295.md)

## Provider survey

Resolve exact method, version, workspace, brand and account before a dry run. On ambiguity, stale evidence or conflicting scope, deny execution. [Provider evidence and review routes](../PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](../REVIEW.md)

## Edition 10 · [Research and provider decisions](../REVIEW-10.md)
- P01 · HubSpot · Require the email filter contract and inspect all candidates
- P02 · Close CRM · Never pass an address as an external ID
- P03 · Google Calendar · On invalid sync token start a fresh generation, keeping local bookings
- P04 · Google Drive · Promote newStartPageToken only after the final page commits
- P05 · Dropbox · Reject the team membership result for folder continuation
- P06 · Slack · Follow next_cursor and deduplicate the thread root
- P07 · Telegram · Advance offset only beyond a durably handled response in a single consumer
- P08 · zendesk · Treat missing visibility as restricted before indexing
- P09 · Front · Deduplicate by message ID and sort by event time with ID tie break
- P10 · Buffer · Require a specific publication instant and zone
- P11 · Meta · Require the effective field on the same account and campaign
- P12 · PayPal · Reconcile the provider case ID before proposing a response
- P13 · Adyen · Reject a session response as capture proof
- P14 · Square Payments · Match merchant, payment, amount and currency before transition
- P15 · Recurly · Match site and invoice ID before comparing revisions
- P16 · Google Analytics · Freeze filters, date bounds and ordering for offset pages
- P17 · WhatsApp · Require matching sender and outbound message evidence
- P18 · Instagram · Require the container status contract
- P19 · Sarvam ai · Require streaming recognition and a final segment signal
- P20 · X.com · Bind the draft revision and visibility to approval and reconcile ambiguous receipts

V10A / V10B · [Research and provider decisions](../REVIEW-10.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md) · Ignore late marks for cleared audio. Apply a correlated correction once and return unmatched corrections to review.

## Companion files
[Manual and Agentic comparison](../CRM.md) · [CRM matrix](../crm/features.csv) · [421 design mappings](../platforms.csv) · [Study decisions](../research/full-text-map.csv) · [25 action checks](../provider-checks.csv)

## Referenced from
[Provider evidence and review routes](../PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](../REVIEW.md) · [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](../research/FT023.md) · [S127 · CausalML: Python Package for Causal Machine Learning](../research/FT127.md) · [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](../research/FT202.md) · [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](../research/FT216.md) · [S295 · Exploring the "Banality" of Deception in Generative AI](../research/FT295.md) · [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](../research/FT126.md) · [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](../research/FT272.md) · [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](../research/FT217.md) · [S130 · Trust and Trustworthiness in Social Recommender Systems](../research/FT130.md) · [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](../research/FT038.md) · [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](../research/FT024.md) · [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](../research/FT015.md) · [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](../research/FT221.md) · [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](../research/FT280.md) · [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](../research/FT101.md) · [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](../research/FT122.md) · [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](../research/FT037.md) · [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](../research/FT044.md) · [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](../research/FT050.md) · [S055 · Telephony Voice Agent for Banking Services](../research/FT055.md) · [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](../research/FT104.md) · [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](../research/FT123.md) · [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](../research/FT222.md) · [S171 · Quantixar: High-Performance Vector Data Management System](../research/FT171.md) · [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](../research/FT220.md) · [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](../research/FT181.md) · [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](../research/FT177.md) · [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](../research/FT089.md) · [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](../research/FT086.md) · [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](../research/FT105.md) · [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](../research/FT183.md) · [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](../research/FT203.md) · [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](../research/FT205.md) · [S267 · Task-Aware Delegation Cues for LLM Agents](../research/FT267.md) · [S079 · Autonomous Deep Agent](../research/FT079.md) · [S082 · Toward Super Agent System with Hybrid AI Routers](../research/FT082.md) · [S159 · Semantic Conflict Model for Collaborative Data Structures](../research/FT159.md) · [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](../research/FT160.md) · [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](../research/FT191.md) · [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](../research/FT134.md) · [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](../research/FT275.md) · [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](../research/FT232.md) · [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](../research/FT233.md) · [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](../research/FT268.md) · [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](../research/FT206.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](../research/FT047.md) · [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](../research/FT189.md) · [X01 · Review without false confidence](../research/design/X01.md) · [X02 · Evidence before recall](../research/design/X02.md) · [X03 · Creative agency](../research/design/X03.md) · [X04 · Work that disappears from metrics](../research/design/X04.md) · [X05 · Voice under uncertainty](../research/design/X05.md) · [X06 · Authority across turns](../research/design/X06.md) · [X07 · Money from imperfect documents](../research/design/X07.md) · [X08 · Editing and correction history](../research/design/X08.md) · [X09 · Attribution discipline](../research/design/X09.md) · [X10 · Phase-aware recovery](../research/design/X10.md) · [X11 · Conflict boundaries](../research/design/X11.md) · [X12 · Measure before optimizing](../research/design/X12.md) · [X13 · Review flags and drift](../research/design/X13.md) · [X14 · Informed delegation](../research/design/X14.md) · [X15 · Visible adoption cost](../research/design/X15.md) · [SwytchFlow](../../README.md) · [SwytchDrive reference coverage](../COVERAGE.md) · [High-level design](HLD.md) · [Technical design entry point](INDEX.md) · [Service · 15 tables](../database/SERVICE.md) · [Control · 24 tables](../database/CONTROL.md) · [CRM · 25 tables](../database/CRM.md) · [R36 · Rust concurrency](../research/R36.md)
