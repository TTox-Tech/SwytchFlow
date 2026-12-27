# Product requirements document

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Provider decisions · [Provider checks and open decisions](PROVIDER-CHECKS-09.md)
- Q11 · Meta · Show last confirmed delivery state
- Q12 · Google Ads · Show pending until the right campaign is paused
- Q13 · Razorpay · Prepare one hosted payment link per approved request
- Q14 · Razorpay · Show capture and settlement separately
- Q15 · Stripe · Show a pending refund with its reserved amount
- Q16 · Whatsapp · Show unknown delivery while evidence is incomplete
- Q17 · Sarvam ai · Offer reviewed notes when live input is unavailable
- Q18 · ElevenLabs · Offer a callback if transfer cannot be confirmed
- Q19 · Twilio · Show redirect in progress
- Q20 · Retell AI · Offer a human follow-up draft
- Q21 · Google Calendar · Offer provisional time slots
- Q22 · Slack · Display the destination before sharing
- Q23 · Instagram · Keep processing distinct from published
- Q24 · PayPal · Show the verified refund reference
- Q25 · YouTube · Show upload and visibility as separate steps

Customer management · [Customer management from inquiry to renewal](crm/DESIGN.md) · [CRM workflows by mode](crm/WORKFLOWS.md) · [SwytchDrive reference and adaptation](crm/REFERENCE.md) · [Ten product name candidates](crm/NAMES.md)

See [Modules and features](MODULES.md) for the 21-module feature catalogue.

## Product decision
Design an open-source, local-first business workspace for people who sell services, content or goods. The first product question is whether an independent editor can turn an informal request into a correctly priced, accepted and settled engagement with less administrative work and no loss of control. The first authorized pilot covers [SP01](sprints/SP01.md). The full paid engagement remains a design target.

## Problem and people
The working hypothesis is that a brief in one channel, a price in another, multiple file versions and a separate payment record force the owner to reconstruct commitments repeatedly. Validate that hypothesis with [Discovery and pilot design](DISCOVERY.md). A solo owner needs the next safe action. A contributor needs a clear assignment and boundaries. A client needs low-friction review of the correct version. Finance needs an explainable balance. The operator needs recovery without duplicate effects.

## Product promises
- Start with a blank or isolated sample workspace and no paid account. Local project data, manual workflows, backup, restore and export remain available during provider outages.
- Every consequential decision has a visible source, responsible person and exact effect. The user can say no, change inputs and inspect what already happened.
- A single project view distinguishes confirmed terms, pending changes, accepted work, delivered artifacts, obligations, verified collections and uncertainty.
- Automation is optional. A manual action and the equivalent supported proposal must obey identical domain validation. The agent cannot grant execution authority.
- Owner-controlled billing, optional self-hosting and independent public builds follow [Product charter](PRODUCT.md), [Cost and quota control](COSTS.md) and [Open-source provenance](LICENSES.md). No provider entitlement is assumed.

## Release slices
- M0 · Planning review. Agree on the problem, actors, measures, security model, licensing boundary and initial fixtures. [Sprint 00 · planning review only](sprints/SP00.md)
- M1 · Offline pilot. Complete phases 00 and 01 without a connector. The proof is [Paper rehearsal for a paid project](WALKTHROUGH.md) with both accepted and rejected amendments, restart and a reconciled balance. Before the full collaboration module, a changed scope is a new recorded agreement version and a manual amendment. Automated change-order impact waits for U039.
- M2 · Assisted client operations. Phases 02–04 add proposal parity, one permitted external channel, teams and scoped review. Block unsupported routes. Require proof of current authority and no duplicate dispatch.
- M3 · Creator and finance operations. Phases 05–07 add versioned production, destination-specific distribution and reviewed financial operations. A channel, jurisdiction or financial action is usable only after its own gate.
- M4 · Voice and adjacent sectors. Phases 08–09 depend on consent, economics, provider capability and observed profession needs. Keep unsupported features absent from supported-capability claims.
- M5 · Operational release. Phase 10 rehearses the complete lifecycle including exit and release provenance. Security, accessibility, budget limits and recoverability start with the first applicable feature.

## Requirements and prioritization
[Functional requirements and release slices](REQUIREMENTS.md) owns the eleven capability requirements. The original 97 U cases remain the acceptance authority. [Sprint-wise development plan](SPRINTS.md) groups work for delivery and [Primary sprint for every case](sprints/BACKLOG.md) supplies the row-level joins. Deferred sector questions stay in [Profession and jurisdiction research backlog](OPEN-QUESTIONS.md). Product outcomes outrank feature counts.

## Success and stop conditions
Use the predeclared usability and time-saving criteria in [Discovery and pilot design](DISCOVERY.md) and metric definitions in [Measurement dictionary](METRICS.md). Count checking and repair time. Compare alternate flows on equivalent jobs. Record missing inputs, outliers, dropouts and the reason a client did not return. Reconsider assisted drafting if correction cost offsets savings. If the offline path is useful but a connector fails capability checks, retain export and withhold claims about that connector.

No observed wrong-recipient action, duplicate external effect, cross-workspace disclosure, unbalanced posting or unrecoverable backup is acceptable in release evidence. Stop the affected rollout on any such result. Passing fixtures do not establish production safety. [Quality requirements and release proof](NFR.md) defines control evidence.

## Non-goals and change authority
The scope exclusions in [Product charter](PRODUCT.md) stand. Preserve existing migration functionality independently. No implementation sprint begins by calendar alone. The maintainer accepts or revises the brief, decides repository placement and explicitly authorizes the first build. Add material scope through [Decision log](DECISIONS.md) with a new scenario, owner, privacy review, cost and acceptance proof.

## Sprint 00 research decisions
See [Research review · what changed and what remains](research/D0-REVIEW.md) for evidence limits. Each row below is a proposed design consequence.

- [X01 · Review without false confidence](research/design/X01.md) · Show the destination, amount, changed term and reason before the explanation. Give refusal equal reach.
- [X02 · Evidence before recall](research/design/X02.md) · Users must be able to distinguish a candidate, a confirmed rate and the terms of an issued agreement.
- [X03 · Creative agency](research/design/X03.md) · Keep exploratory suggestions separate from applied changes. Let the owner continue unrelated work during generation.
- [X04 · Work that disappears from metrics](research/design/X04.md) · Capture review effort and agreed automation restrictions. Let workers inspect and correct their own entries.
- [X05 · Voice under uncertainty](research/design/X05.md) · Allow text correction and human transfer. Read back amounts and dates. Never disclose on voice identity alone.
- [X06 · Authority across turns](research/design/X06.md) · A user's preferences can change the wording of a draft but cannot expand authority or choose a new destination.
- [X07 · Money from imperfect documents](research/design/X07.md) · Display source, normalized amount, currency, line arithmetic and uncertainty together before issue.
- [X08 · Editing and correction history](research/design/X08.md) · Distinguish a requested timestamp from a suggested highlight. Let an editor attach a scoped correction reason.
- [X09 · Attribution discipline](research/design/X09.md) · Expose source, denominator, observation window and missing records. Avoid causal claims about engagement without a credible comparison.
- [X10 · Phase-aware recovery](research/design/X10.md) · An interrupted action shows its last known effect and a specific safe next step.
- [X11 · Conflict boundaries](research/design/X11.md) · Keep both draft values and make disagreement visible. Never select a price by device timestamp.
- [X12 · Measure before optimizing](research/design/X12.md) · Long imports must not starve urgent controls. Keep contact matching reviewable under memory pressure.
- [X13 · Review flags and drift](research/design/X13.md) · Show why an anomaly was flagged and permit a human decision. A flag cannot move funds.
- [X14 · Informed delegation](research/design/X14.md) · Show delegated actions, limits and expiry before granting access. Refusal must preserve unrelated local work.
- [X15 · Visible adoption cost](research/design/X15.md) · Demonstrate one useful local outcome before requesting a paid connection.

## Review S015 · SP10 · proposed amendment

Show what applies once, what persists, and what remains unexecuted. Never switch a merchant, sender or ad account silently. [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](research/FT015.md)

## Review S023 · SP15 · proposed amendment

Let freelancers show verification and unpaid revision effort privately. Never use the creation method to set a discounted rate. [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](research/FT023.md)

## Review S024 · SP15 · proposed amendment

Show a private comparison of offered price, accepted terms and realized receipts per total hour. Faster completion must never lower a quote automatically. [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](research/FT024.md)

## Review S037 · SP25 · proposed amendment

Show the original spelling of names beside any transliteration. A similar sound is never sufficient to join customers. [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](research/FT037.md)

## Review S038 · SP25 · proposed amendment

Support mixed Hindi-English text correction. Never infer amount accuracy from average transcript quality. Confirm party, amount, currency and date before an effect. [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](research/FT038.md)

## Review S044 · SP25 · proposed amendment

Keep negation and unit corrections visible before accepting a voice note. [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](research/FT044.md)

## Review S047 · SP26 · proposed amendment

Let callers correct a date or amount mid-sentence. Never interpret a short acknowledgement or silence as approval. Offer a human handoff if speech cannot be interrupted reliably. [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md)

## Review S050 · SP26 · proposed amendment

A caller can interrupt, repeat or request a human. Silence and brief acknowledgements cannot authorize an action. [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](research/FT050.md)

## Review S055 · SP25 · proposed amendment

Offer unrecorded intake and human assistance. Never request a spoken PIN or treat caller ID as verified identity. [S055 · Telephony Voice Agent for Banking Services](research/FT055.md)

## Review S079 · SP06 · proposed amendment

When a client changes the brief, show which commitments need review, which work stands and which actions already happened. Offer pause and resume. [S079 · Autonomous Deep Agent](research/FT079.md)

## Review S082 · SP06 · proposed amendment

Offer manual completion when the chosen agent is offline. Disclose the processing destination and estimated cost before any optional route change. [S082 · Toward Super Agent System with Hybrid AI Routers](research/FT082.md)

## Review S086 · SP09 · proposed amendment

Separate what the customer said, the proposed interpretation and unanswered questions. Never turn simulated reactions into endorsements. [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](research/FT086.md)

## Review S089 · SP09 · proposed amendment

Show source links for each amount, date and promised result. Let a reviewer inspect disagreements and explicitly remove unsupported claims from the draft. [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](research/FT089.md)

## Review S101 · SP08 · proposed amendment

Show every proposed amount with its source region, original spelling and nearby label. Do not post a ledger entry from recognition alone. [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](research/FT101.md)

## Review S104 · SP08 · proposed amendment

Show which label justifies a proposed amount. Require review for competing totals and never book from extraction alone. [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](research/FT104.md)

## Review S105 · SP08 · proposed amendment

Review every extracted line item alongside its source. Show estimated highlights and unresolved rare fields. [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](research/FT105.md)

## Review S122 · SP13 · proposed amendment

Show a no-contact option, expected cost, eligibility exclusions and uncertainty. An infeasible plan stays a draft. [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](research/FT122.md)

## Review S123 · SP13 · proposed amendment

Show denominator, control, cost and uncertainty for each offer. Keep insufficient evidence visible in U034. Never predict a guaranteed return. [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](research/FT123.md)

## Review S126 · SP13 · proposed amendment

Keep visit, inquiry, paid conversion and incremental contribution separate. Never promise a 3.9× sales return from this benchmark. [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](research/FT126.md)

## Review S127 · SP13 · proposed amendment

Separate observed response from incremental effect. Show eligible, assigned, delivered and outcome counts for each variant. Hide causal language without a reviewed experiment. [S127 · CausalML: Python Package for Causal Machine Learning](research/FT127.md)

## Review S130 · SP11 · proposed amendment

Always offer chronological access to every eligible lead. Show ranking reasons and missing data. A low rank cannot silently discard a lead. [S130 · Trust and Trustworthiness in Social Recommender Systems](research/FT130.md)

## Review S134 · SP11 · proposed amendment

Show which lead sources have received no review even when conversion among reviewed leads looks strong. Do not infer sensitive categories from profiles. [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](research/FT134.md)

## Review S159 · SP16 · proposed amendment

Show why two edits conflict even if they changed different fields. Keep both offline drafts and offer a reviewed resolution. [S159 · Semantic Conflict Model for Collaborative Data Structures](research/FT159.md)

## Review S160 · SP16 · proposed amendment

Distinguish a saved local draft from a complete shared revision. A partial view cannot confirm settlement or approval. [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](research/FT160.md)

## Review S171 · SP09 · proposed amendment

Corrections must replace stale suggestions immediately. Offer exact scoped lookup when similarity search is unavailable. [S171 · Quantixar: High-Performance Vector Data Management System](research/FT171.md)

## Review S177 · SP09 · proposed amendment

For remembered facts show the source and last confirmation. Offer manual lookup when a search result is stale or absent. [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](research/FT177.md)

## Review S181 · SP03 · proposed amendment

Present possible duplicates with matching and conflicting fields. Let a reviewer link, keep separate or undo a link without losing either timeline. [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](research/FT181.md)

## Review S183 · SP22 · proposed amendment

A dispute warning opens an evidence review with the real response deadline. Never accuse a customer or reject a refund from a score. [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](research/FT183.md)

## Review S189 · SP22 · proposed amendment

Show unresolved payment flags as pending review. Keep the dispute deadline visible independently of score. A flag cannot initiate a refund or dispute. [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](research/FT189.md)

## Review S191 · SP22 · proposed amendment

Show confirmed outcomes, unresolved cases and reviewer workload separately. Overall accuracy cannot justify a fraud label. [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](research/FT191.md)

## Review S202 · SP14 · proposed amendment

Both modes show only permitted customer fields. Losing access cancels pending work in that scope and preserves unrelated project access. [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](research/FT202.md)

## Review S203 · SP14 · proposed amendment

Show why a team member has access and what remains after revoking one grant. Never silently extend access to another client. [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](research/FT203.md)

## Review S205 · SP14 · proposed amendment

Display effective permissions and review urgency separately. Explain why a grant needs attention and when supporting events were last seen. [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](research/FT205.md)

## Review S206 · SP14 · proposed amendment

After a membership change, explain which action is unavailable without exposing another client’s existence. Both modes must deny on the same facts. [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](research/FT206.md)

## Review S216 · SP16 · proposed amendment

Let an invited reviewer inspect the original, suggestion and example one at a time. A creator may apply selected edits locally. Contacting a coach remains a separate decision. [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](research/FT216.md)

## Review S217 · SP16 · proposed amendment

Offer a short neutral spoken summary and a private text review path. Users can resume without speaking client details. Never infer mode from demographics. [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](research/FT217.md)

## Review S220 · SP16 · proposed amendment

Every client can inspect the original revision, ask for clarification, decline or pause without writing a prompt. Make the audience and consequence explicit. [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](research/FT220.md)

## Review S221 · SP12 · proposed amendment

Offer typed help, stop and human handoff alongside visible buttons. Measure successful resolution, not message volume. Never republish customer questions as community examples. [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](research/FT221.md)

## Review S222 · SP16 · proposed amendment

Give the invited reviewer a choice of text or private readback and a visible way to correct misunderstood figures. No automatic playback. [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](research/FT222.md)

## Review S232 · SP31 · proposed amendment

During an incident distinguish unsent, sent with unknown outcome and verified effects. Let the owner suspend new dispatch and inspect outstanding receipts. [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](research/FT232.md)

## Review S233 · SP25 · proposed amendment

Before local voice-note analysis, distinguish model storage from operating memory. Keep manual note entry available when resources are insufficient. [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](research/FT233.md)

## Review S267 · SP14 · proposed amendment

Before an invitation, show the task, assignee, included assets, uncertainty and reviewer. Let the person correct or cancel without sending anything. [S267 · Task-Aware Delegation Cues for LLM Agents](research/FT267.md)

## Review S268 · SP14 · proposed amendment

Let a subcontractor see the agreed brief, who owns the next step and what changed while away. Keep internal pricing and private discussions out of that view. [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](research/FT268.md)

## Review S272 · SP14 · proposed amendment

Let a reviewer explicitly save a correction and its rationale within a project. A later worker sees the source and can reject the suggestion. Prior sign-off grants no release authority. [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](research/FT272.md)

## Review S275 · SP18 · proposed amendment

Show cancel requested until the export worker acknowledges or recovery determines its status. Preserve the last usable output. [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](research/FT275.md)

## Review S280 · SP01 · proposed amendment

Start with a single owner, one frequent job, a manual baseline and an explicit stopping rule. Show the first correct local project before any connector request. [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](research/FT280.md)

## Review S295 · SP02 · proposed amendment

Optional permission begins unset. Allow and decline have equal prominence. A refusal survives restart and mode change. A user can reopen settings without losing the draft. [S295 · Exploring the "Banality" of Deception in Generative AI](research/FT295.md)

## Provider survey

Offer only verified capabilities in the selected workspace. Keep drafts and exports available when a provider is blocked. [Provider evidence and review routes](PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](REVIEW.md)

## Edition 10 · [Research and provider decisions](REVIEW-10.md)
- P01 · HubSpot · Review possible contacts by email
- P02 · Close CRM · Allow ID lookup when email search is unavailable
- P03 · Google Calendar · Show availability as stale during resync
- P04 · Google Drive · Show incomplete media intake until the last page
- P05 · Dropbox · Offer manual file intake
- P06 · Slack · Mark partial threads as incomplete
- P07 · Telegram · Keep missed messages recoverable
- P08 · zendesk · Keep private support notes outside customer replies
- P09 · Front · Show conversation history in timeline order
- P10 · Buffer · Distinguish queued from scheduled content
- P11 · Meta · Show when delivery state is unknown
- P12 · PayPal · Show dispute status and response deadline
- P13 · Adyen · Keep payment unconfirmed after checkout
- P14 · Square Payments · Track one refund by its ID
- P15 · Recurly · Preview imported invoices without reissuing them
- P16 · Google Analytics · Show coverage and reporting period
- P17 · WhatsApp · Show unknown receipt until linked
- P18 · Instagram · Keep processing visible
- P19 · Sarvam ai · Offer typed fallback for live speech
- P20 · X.com · Preview a post on the exact account

V10A / V10B · [Research and provider decisions](REVIEW-10.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md) · Show the corrected intake for review and distinguish uncertain playback from a confirmed appointment.

## Companion files
[Manual and Agentic comparison](./CRM.md) · [CRM matrix](crm/features.csv) · [Browse the module cards](./MODULES.md) · [Feature matrix](modules.csv) · [Sprint register](sprints/delivery.csv) · [Atomic commit plan](sprints/atomic-commits.csv) · [Case assignments](sprints/requirements.csv) · [421 design mappings](platforms.csv) · [Study decisions](research/full-text-map.csv) · [25 action checks](provider-checks.csv)

## Referenced from
[Provider evidence and review routes](PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](REVIEW.md) · [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](research/FT023.md) · [S127 · CausalML: Python Package for Causal Machine Learning](research/FT127.md) · [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](research/FT202.md) · [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](research/FT216.md) · [S295 · Exploring the "Banality" of Deception in Generative AI](research/FT295.md) · [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](research/FT126.md) · [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](research/FT272.md) · [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](research/FT217.md) · [S130 · Trust and Trustworthiness in Social Recommender Systems](research/FT130.md) · [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](research/FT038.md) · [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](research/FT024.md) · [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](research/FT015.md) · [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](research/FT221.md) · [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](research/FT280.md) · [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](research/FT101.md) · [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](research/FT122.md) · [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](research/FT037.md) · [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](research/FT044.md) · [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](research/FT050.md) · [S055 · Telephony Voice Agent for Banking Services](research/FT055.md) · [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](research/FT104.md) · [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](research/FT123.md) · [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](research/FT222.md) · [S171 · Quantixar: High-Performance Vector Data Management System](research/FT171.md) · [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](research/FT220.md) · [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](research/FT181.md) · [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](research/FT177.md) · [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](research/FT089.md) · [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](research/FT086.md) · [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](research/FT105.md) · [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](research/FT183.md) · [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](research/FT203.md) · [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](research/FT205.md) · [S267 · Task-Aware Delegation Cues for LLM Agents](research/FT267.md) · [S079 · Autonomous Deep Agent](research/FT079.md) · [S082 · Toward Super Agent System with Hybrid AI Routers](research/FT082.md) · [S159 · Semantic Conflict Model for Collaborative Data Structures](research/FT159.md) · [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](research/FT160.md) · [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](research/FT191.md) · [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](research/FT134.md) · [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](research/FT275.md) · [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](research/FT232.md) · [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](research/FT233.md) · [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](research/FT268.md) · [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](research/FT206.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md) · [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](research/FT189.md) · [X01 · Review without false confidence](research/design/X01.md) · [X02 · Evidence before recall](research/design/X02.md) · [X03 · Creative agency](research/design/X03.md) · [X04 · Work that disappears from metrics](research/design/X04.md) · [X05 · Voice under uncertainty](research/design/X05.md) · [X06 · Authority across turns](research/design/X06.md) · [X07 · Money from imperfect documents](research/design/X07.md) · [X08 · Editing and correction history](research/design/X08.md) · [X09 · Attribution discipline](research/design/X09.md) · [X10 · Phase-aware recovery](research/design/X10.md) · [X11 · Conflict boundaries](research/design/X11.md) · [X12 · Measure before optimizing](research/design/X12.md) · [X13 · Review flags and drift](research/design/X13.md) · [X14 · Informed delegation](research/design/X14.md) · [X15 · Visible adoption cost](research/design/X15.md) · [SwytchFlow](../README.md) · [Current state](STATE.md) · [Product charter](PRODUCT.md) · [Documentation ownership and change control](DOCS.md) · [Sprint 00 · planning review only](sprints/SP00.md)
