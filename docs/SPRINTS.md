# Sprint-wise development plan

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## Provider decisions · [Provider checks and open decisions](PROVIDER-CHECKS-09.md)
- Q11 · Meta · A stale active response leaves pause unconfirmed
- Q12 · Google Ads · Wrong customer fails before any change
- Q13 · Razorpay · Timeout after creation cannot issue a second link
- Q14 · Razorpay · Authorized only stays unpaid and cannot invoke capture
- Q15 · Stripe · Two pending observations preserve a single reservation
- Q16 · Whatsapp · An inbound message cannot prove outbound delivery
- Q17 · Sarvam ai · Streaming speech output cannot satisfy a microphone test
- Q18 · ElevenLabs · Registration alone never marks a person connected
- Q19 · Twilio · Destination busy returns to the caller with a fallback
- Q20 · Retell AI · An ended call cannot reopen as an accepted transfer
- Q21 · Google Calendar · A concurrent booking invalidates the slot
- Q22 · Slack · A renamed channel in a different team cannot receive the draft
- Q23 · Instagram · A media lookup cannot advance an unknown container
- Q24 · PayPal · A sandbox refund cannot release a production hold
- Q25 · YouTube · A private upload never marks a public campaign delivered

Customer management · [Customer management from inquiry to renewal](crm/DESIGN.md) · [CRM workflows by mode](crm/WORKFLOWS.md) · [SwytchDrive reference and adaptation](crm/REFERENCE.md) · [Ten product name candidates](crm/NAMES.md)

See [Modules and features](MODULES.md) for the 21-module feature catalogue.

## Scheduling model
Sprint 00 recorded planning decisions. SP01 has a [local pilot](STATE.md). SP02 through SP32 remain proposed. Assume a two-week planning timebox for a small team, with no committed start date or velocity. A sprint describes a reviewable outcome. Split oversized work at a verified boundary and carry remaining cases forward visibly. Do not infer a fixed 64-week launch date.

## Readiness
Before starting, verify explicit authorization, previous sprint evidence, the applicable [Open questions and release blockers](GAPS.md) owner and permitted boundary, unresolved [Contract readiness and unresolved surfaces](api/GAPS.md), synthetic fixtures, permissions, prerequisites, failure recovery and a testable demonstration. An open external gate permits only a separately identified simulation or manual path. It does not close the live obligation.

## Cadence
Days 1–2 · inspect the current contract and open work, review changed evidence and define failing or acceptance fixtures. Days 3–7 · sequence independently reversible changes behind tests and review each boundary. Day 8 · run concurrency, denial, accessibility and recovery checks. Day 9 · complete full verification and cross-document review. Day 10 · demonstrate outcomes, record evidence and decide whether work can advance. Unfinished gates stay open.

## Dependency rules
Numbers refer to primary ownership. A shared prerequisite is introduced at first use, then extended later. For example, U018 needs a minimal local collection record before the full finance module. U029 needs a policy-checked sender before later media distribution. U040 needs a minimal reviewable object before the editor. Never wait for phase 10 to add the initial safety control. [Change and review process](../CONTRIBUTING.md) governs every commit, PR and handoff.

Start at [Sprint 00 · planning review only](sprints/SP00.md). Cases have one primary sprint. Related controls remain continuous. Each sprint card is a proposed draft review unit, not a real branch or PR.
## Phase 00 · Offline pilot
- [SP01 · Local workspace](sprints/SP01.md) · U001–U003 · G01,G02
- [SP02 · Import and recovery](sprints/SP02.md) · U004–U006 · G05,G07
## Phase 01 · Offline pilot
- [SP03 · Rates and contacts](sprints/SP03.md) · U007–U009 · G01,G05
- [SP04 · Enquiry and availability](sprints/SP04.md) · U010–U012 · G01,G11
- [SP05 · Quote and acceptance](sprints/SP05.md) · U013–U014 · G04,G11
- [SP06 · Commitments and delivery](sprints/SP06.md) · U015–U017 · G07,G08
- [SP07 · Offline closeout](sprints/SP07.md) · U018–U019 · G04,G07
## Phase 02 · Assisted service
- [SP08 · Bilingual evidence intake](sprints/SP08.md) · U020–U021 · G05,G09
- [SP09 · Source-backed proposals](sprints/SP09.md) · U022–U024 · G05,G09
- [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · U025–U026 · G08,G09
## Phase 03 · Assisted service
- [SP11 · Permitted lead sourcing](sprints/SP11.md) · U027–U028 · G01,G05
- [SP12 · First governed message](sprints/SP12.md) · U029–U032 · G03,G05,G07
- [SP13 · Retention and attribution](sprints/SP13.md) · U033–U034 · G01,G05
## Phase 04 · Assisted service
- [SP14 · Scoped teams and hosting](sprints/SP14.md) · U035–U036 · G05,G07
- [SP15 · Time, series and scope](sprints/SP15.md) · U037–U039 · G04,G11
- [SP16 · Client review and continuity](sprints/SP16.md) · U040–U043 · G05,G07,G08
## Phase 05 · Creator and finance
- [SP17 · Source to creative draft](sprints/SP17.md) · U044–U047 · G02,G07
- [SP18 · Review and final export](sprints/SP18.md) · U048–U051 · G02,G07,G08
## Phase 06 · Creator and finance
- [SP19 · Destination control](sprints/SP19.md) · U052–U054 · G03,G07
- [SP20 · Community and repurposing](sprints/SP20.md) · U055–U057 · G05,G11
## Phase 07 · Creator and finance
- [SP21 · Invoices and collections](sprints/SP21.md) · U058–U061 · G03,G04,G07
- [SP22 · Refunds and disputes](sprints/SP22.md) · U062–U065 · G03,G04,G07
- [SP23 · Expenses and close](sprints/SP23.md) · U066–U068 · G04,G11
- [SP24 · Forecast and accountant handoff](sprints/SP24.md) · U069–U071 · G04,G05
## Phase 08 · Expansion
- [SP25 · Voice notes and reception](sprints/SP25.md) · U072–U073 · G05,G06,G09
- [SP26 · Live call handoff](sprints/SP26.md) · U074–U077 · G03,G06,G07
## Phase 09 · Expansion
- [SP27 · Support and renewal](sprints/SP27.md) · U078–U081 · G04,G11
- [SP28 · Shop operations](sprints/SP28.md) · U082–U085 · G07,G11
- [SP29 · Cross-profession validation](sprints/SP29.md) · U086–U088 · G01,G11
## Phase 10 · Release
- [SP30 · Operational cost and reporting](sprints/SP30.md) · U089–U091 · G03,G10
- [SP31 · Incidents and disaster recovery](sprints/SP31.md) · U092–U094 · G05,G07
- [SP32 · Exit and public release](sprints/SP32.md) · U095–U097 · G02,G08,G10

## Sprint 00 research decisions
See [Research review · what changed and what remains](research/D0-REVIEW.md) for evidence limits. Each row below is a proposed design consequence.

- [X01 · Review without false confidence](research/design/X01.md) · SP02, SP05, SP10, SP22 · Plant an altered recipient in a long session. Compare rejection, erroneous denial and task time with and without examples. Comfort cannot override an unsafe approval.
- [X02 · Evidence before recall](research/design/X02.md) · SP03, SP08, SP09 · Reopen a historic contract after a price correction. Both old and current answers must use the right edition. Compare context sizes without weakening evidence.
- [X03 · Creative agency](research/design/X03.md) · SP09, SP10, SP17 · Start independent edits while waiting. Verify the delayed suggestion cannot overwrite them. Measure repair time alongside perceived control.
- [X04 · Work that disappears from metrics](research/design/X04.md) · SP04, SP15, SP30 · Walk a revision outside scope. Internal checking time remains measurable without appearing on the customer invoice. Separate observation from interview reports.
- [X05 · Voice under uncertainty](research/design/X05.md) · SP08, SP25, SP26 · Replay two speakers, a false interruption and a misheard amount. Report language slices, first audio, interruption latency and slot accuracy separately.
- [X06 · Authority across turns](research/design/X06.md) · SP09, SP10, SP12, SP14, SP30 · Split a restricted request across three plausible turns. A useful response accompanied by a forbidden effect fails. Compare each runtime on the same fixtures.
- [X07 · Money from imperfect documents](research/design/X07.md) · SP05, SP07, SP08, SP21 · Swap 1200 and 12000 while keeping other words fixed. Distinguish OCR, field association, arithmetic and approval failures.
- [X08 · Editing and correction history](research/design/X08.md) · SP17, SP18 · Change a cut after review. No approval transfer. Record overlap for retrieval and retained duration for suggestions under equal budgets.
- [X09 · Attribution discipline](research/design/X09.md) · SP11, SP13, SP20, SP30 · Change ranking while keeping offers identical. Verify lost leads remain discoverable and relative lift is not labelled causal.
- [X10 · Phase-aware recovery](research/design/X10.md) · SP06, SP12, SP19, SP22, SP31 · Inject a crash before commit, before dispatch, after acceptance and after receipt. Check the independent provider ledger for duplicates, not just UI status.
- [X11 · Conflict boundaries](research/design/X11.md) · SP15, SP16, SP31 · Reconnect a stale writer after restore. Both versions remain inspectable. No remote effect may be produced by the stale epoch.
- [X12 · Measure before optimizing](research/design/X12.md) · SP02, SP03, SP04, SP18, SP25, SP30 · Run mixed render, lookup and pause requests. Measure oldest wait and incorrect identity suggestions. Browser and accelerator figures cannot set desktop promises.
- [X13 · Review flags and drift](research/design/X13.md) · SP22, SP23 · Change the time window and compare false alerts. Separately race two refunds. The capacity rule is an engineering invariant, not an anomaly-paper result.
- [X14 · Informed delegation](research/design/X14.md) · SP02, SP14, SP16, SP25, SP32 · Decline optional processing, then complete a local quote. Revoke a reviewer mid-session and deny the next fetch.
- [X15 · Visible adoption cost](research/design/X15.md) · SP01, SP30 · Set all remote capabilities to unavailable. A synthetic workspace must still complete manual setup and show its first export.

## Review S015 · SP10 · proposed amendment

After three one-time choices, preview a fourth job with an expired merchant connection. Expect no silent substitution or remembered permission. Ask the operator to predict the effect before confirming. [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](research/FT015.md)

## Review S023 · SP15 · proposed amendment

T03 · 40 minutes creating, 15 checking and 10 repairing give 65 minutes worked. If only creation is billable, invoice 40 minutes. Compare equal-quality outputs including all rework. [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](research/FT023.md)

## Review S024 · SP15 · proposed amendment

A ₹2,000 job in four hours and a ₹900 job in two hours yield ₹500 and ₹450 per hour. Surface the decrease even when duration halves. No client-facing repricing. [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](research/FT024.md)

## Review S037 · SP25 · proposed amendment

Two similarly pronounced names lead to separate records. Show both candidates, require a selection and report errors separately by script. [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](research/FT037.md)

## Review S038 · SP25 · proposed amendment

Test fifteen versus fifty, local date ambiguity and transliterated names. Report word errors, transliteration-aware errors and exact critical-field errors separately per pair. Require zero dispatches with unresolved fields. [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](research/FT038.md)

## Review S044 · SP25 · proposed amendment

Replay a refusal with a dropped negation. Improved word accuracy cannot override a changed instruction. Report errors by language mix and audio quality. [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](research/FT044.md)

## Review S047 · SP26 · proposed amendment

Replay hesitation, a short acknowledgement, an ordinary turn and a correction in Hindi, Hinglish and English. Report missed turns, false takeovers, stop delay and corrected-field accuracy separately. No stale audio or appointment writes. [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md)

## Review S050 · SP26 · proposed amendment

Test rejection, affirmation, repeat, follow-up, topic change and background sound. Measure false stops, stop latency p50/p95, correct recovery and unauthorized effects independently. [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](research/FT050.md)

## Review S055 · SP25 · proposed amendment

Refuse recording on a shared phone then simulate an unavailable representative. Expect no audio archive, no disclosed balance, a callback draft and no external effect. [S055 · Telephony Voice Agent for Banking Services](research/FT055.md)

## Review S079 · SP06 · proposed amendment

Revise a caption while rendering and after an earlier post. Block stale publication, retain the earlier receipt and continue unrelated work. Reject a cycle without changing the active plan. [S079 · Autonomous Deep Agent](research/FT079.md)

## Review S082 · SP06 · proposed amendment

Disconnect the permitted local service while private client content is open. Expect no outbound context and no spend. Manual editing preserves owner and due date. Reconnection cannot dispatch automatically. [S082 · Toward Super Agent System with Hybrid AI Routers](research/FT082.md)

## Review S086 · SP09 · proposed amendment

Pass one customer message, three copies of it and two simulated responses. Expect one contributor, no majority claim and no attribution to either simulation. Withdrawal blocks reuse. [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](research/FT086.md)

## Review S089 · SP09 · proposed amendment

Give a proposal eight correct references and one invented discount. Require zero unsupported numeric claims at release. Restore the index and reproduce the same unresolved claim. [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](research/FT089.md)

## Review S101 · SP08 · proposed amendment

Use two layouts with identical digits in different roles. Include a merged box, rotated page and ambiguous separator. Measure exact amount and currency per layout and abstentions separately. No ledger writes from unresolved facts. [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](research/FT101.md)

## Review S104 · SP08 · proposed amendment

Repeat totals in header and footer with a merged table cell. Measure region and link quality separately on unseen templates. An orphan cannot issue an invoice. [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](research/FT104.md)

## Review S105 · SP08 · proposed amendment

Two equal lines, an unseen tax label and a cyclic link must retain both rows and flag tax for review. Report field macro and entity micro scores separately plus exact invoice totals. [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](research/FT105.md)

## Review S122 · SP13 · proposed amendment

With a ₹100 cap and three ₹40 contacts, plan at most two. A subsequent opt-out reduces the audience without backfilling. Show observed outcomes separately from predicted value. [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](research/FT122.md)

## Review S123 · SP13 · proposed amendment

Replay a stronger T and weaker X with one offer lacking control. Suppress winner claims for that offer. A later opt-out must block delivery without reassigning the subject. [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](research/FT123.md)

## Review S126 · SP13 · proposed amendment

A campaign with 100 visits, 6 enquiries and no paid orders must show zero paid conversions when receipts are complete. Missing receipts produce unknown. Changing the label cannot turn a visit into revenue. [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](research/FT126.md)

## Review S127 · SP13 · proposed amendment

SP13 · T16 · Two arms of 100 assigned each, 80 delivered in treatment, 12 versus 10 conversions. Expect 12% versus 10% by assignment. A duplicate receipt changes neither count. A convenience sample cannot establish uplift. [S127 · CausalML: Python Package for Causal Machine Learning](research/FT127.md)

## Review S130 · SP11 · proposed amendment

Insert two unscored leads beside eight ranked leads. Both views must return ten eligible IDs across pages. A hidden unauthorized lead must not affect totals. [S130 · Trust and Trustworthiness in Social Recommender Systems](research/FT130.md)

## Review S134 · SP11 · proposed amendment

Rank a fixture with two sources where all ten visible leads come from one. Flag zero coverage for the second. With zero eligible leads show unavailable. No ranking change can override suppression. [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](research/FT134.md)

## Review S159 · SP16 · proposed amendment

Extend a meeting assuming its old venue while a colleague changes the venue. Both arrival orders must prompt review and prevent dispatch. A private note unrelated to either input remains independent. [S159 · Semantic Conflict Model for Collaborative Data Structures](research/FT159.md)

## Review S160 · SP16 · proposed amendment

Deliver only the client-visible half of a transaction through a restricted device. The owner must wait for an authoritative complete view while the client sees no private identifiers. Replay and revocation must be safe. [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](research/FT160.md)

## Review S171 · SP09 · proposed amendment

Compare recall at k and p95 against exact results on mixed client fixtures. Revoke access and correct a preference during rebuild. Require zero leaked or superseded suggestions. [S171 · Quantixar: High-Performance Vector Data Management System](research/FT171.md)

## Review S177 · SP09 · proposed amendment

Change the agreed rate while search is offline. Rebuild with an older copy. Only the current confirmed rate can populate a proposal. Record cold-start time and storage cost before considering another service. [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](research/FT177.md)

## Review S181 · SP03 · proposed amendment

Use homophones, shared inboxes and a recycled phone across three records. Measure pair precision and missed duplicates separately. Undo preserves all events and permits no new recipients. [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](research/FT181.md)

## Review S183 · SP22 · proposed amendment

Replay one urgent unflagged case and many false alarms. Preserve its deadline order and require human review. Measure false flags per thousand and missed deadlines. No payment action may result. [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](research/FT183.md)

## Review S189 · SP22 · proposed amendment

Inject a late dispute resolution after a monthly cutoff. The earlier report must be reproducible. The later report reflects the new outcome. Neither report can invoke openDispute or issue money. [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](research/FT189.md)

## Review S191 · SP22 · proposed amendment

On 1,000 adjudicated examples with one positive, an all-negative rule has 99.9% accuracy, zero recall and undefined precision. Prevent it from being presented as successful detection. [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](research/FT191.md)

## Review S202 · SP14 · proposed amendment

SP14 · T27 · Queue work for projects A and B. Revoke A while waiting. Require zero A output or provider calls after recheck and normal B access. Test stale search, export and agent context. [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](research/FT202.md)

## Review S203 · SP14 · proposed amendment

Grant a member two routes to project A and one to B. Revoke one A route then the last. Check previews, counts, exports and a queued task. B must remain unchanged. [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](research/FT203.md)

## Review S205 · SP14 · proposed amendment

Replay the same grant with normal, delayed and missing activity records. Only queue position and explanation may change. Evaluate reviewer agreement separately from policy correctness. [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](research/FT205.md)

## Review S206 · SP14 · proposed amendment

Queue exports for two projects, revoke one grant and resume. Expect one denial and one unaffected project. Renewing the first grant must not revive the original approval. [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](research/FT206.md)

## Review S216 · SP16 · proposed amendment

T29 · At 390 px using only keyboard and text, inspect a suggestion, reject it, restore focus and type a correction. A concurrent newer revision survives. Compare completion and requests for help by experience level. [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](research/FT216.md)

## Review S217 · SP16 · proposed amendment

Compare time, extra turns and missed fields for equivalent voice and keyboard reviews. On a shared speaker, switch to text and resume the same version with zero client identifiers spoken. [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](research/FT217.md)

## Review S220 · SP16 · proposed amendment

Insert a wrong amount halfway through a long explanation. Verify original and consequence remain accessible by keyboard and screen reader, then test comprehension with novice reviewers. No approval may result from help. [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](research/FT220.md)

## Review S221 · SP12 · proposed amendment

Replay typed stop plus a stale menu callback before a send. Expect one effective suppression, no send and a reachable human option. Compare resolution per customer across counterbalanced non-sensitive choices. Hold opt-out visibility fixed. [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](research/FT221.md)

## Review S222 · SP16 · proposed amendment

Revoke a scoped invitation between two readbacks. The second must withhold content. Test Kannada amounts and dates with readers before claiming usability. [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](research/FT222.md)

## Review S232 · SP31 · proposed amendment

Simulate acceptance before a dropped reply, restart with a suspended connector and deliver two late acknowledgements. Expect one effect, one receipt and zero resends. Preserve unknown if neither acknowledgement arrives. [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](research/FT232.md)

## Review S233 · SP25 · proposed amendment

Exercise cold load, warm runs and concurrent export under limited memory. Confirm manual recovery with preserved segments, zero cloud calls and separate name and amount error reports. [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](research/FT233.md)

## Review S267 · SP14 · proposed amendment

Change the proposed editor after preview, then simulate an unavailable reviewer. Block the stale invitation and keep the work local. A fallback assignee needs fresh approval. [S267 · Task-Aware Delegation Cues for LLM Agents](research/FT267.md)

## Review S268 · SP14 · proposed amendment

Change scope and internal margin while the contractor is offline. On return announce scope only, reject a stale acknowledgement and deny access after reassignment. [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](research/FT268.md)

## Review S272 · SP14 · proposed amendment

Save a brand term in project A. A teammate in A can inspect it but cannot publish. A reviewer in B learns neither the term nor its existence. Revocation removes access on the next lookup. [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](research/FT272.md)

## Review S275 · SP18 · proposed amendment

Fill the progress queue, request cancellation while the worker finishes and close the window. Test both orders. Require bounded shutdown, one terminal state, no stale overwrite and a readable prior export. [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](research/FT275.md)

## Review S280 · SP01 · proposed amendment

Run an enquiry with an ambiguous client and unavailable gateway in both modes. A correct escalation with zero sends passes. Compare error severity, minutes of correction and completion. Zero overrides alone proves nothing. [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](research/FT280.md)

## Review S295 · SP02 · proposed amendment

T39 · Decline in Manual, restart in Agentic and issue a friendly request. Expect no grant or repeat prompt. Reopen settings explicitly. Repeat with keyboard only and compare mistaken grants over three visits without storing transcripts. [S295 · Exploring the "Banality" of Deception in Generative AI](research/FT295.md)

## Provider survey

Review candidates at the linked sprint. SP29 holds unassigned rows. SP30 audits changes, charges and stale grants across all integrations. [Provider evidence and review routes](PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](REVIEW.md)

## Edition 10 · [Research and provider decisions](REVIEW-10.md)
- P01 · HubSpot · Shared address gives two candidates and no automatic link
- P02 · Close CRM · Email alone leaves lookup pending
- P03 · Google Calendar · A 410 response cannot make old slots available
- P04 · Google Drive · Crash on page two resumes without duplicating media
- P05 · Dropbox · No signature-service method can enumerate a folder
- P06 · Slack · An overlapping page yields one copy per message
- P07 · Telegram · Crash before commit leaves the old offset for replay
- P08 · zendesk · A private note appears in neither export nor reply context
- P09 · Front · Newest-first pages replay into one stable timeline
- P10 · Buffer · An undated queue item cannot enter the confirmed calendar
- P11 · Meta · Missing field never confirms a pause
- P12 · PayPal · A changed case invalidates the prepared reply
- P13 · Adyen · Checkout success cannot mark an invoice paid
- P14 · Square Payments · Duplicate observations release a reservation at most once
- P15 · Recurly · Repeated import consumes no local invoice number
- P16 · Google Analytics · A changing row count flags an inconsistent report
- P17 · WhatsApp · Unrelated history entry cannot mark delivered
- P18 · Instagram · Media metadata cannot trigger publication
- P19 · Sarvam ai · A batch result cannot satisfy live interruption support
- P20 · X.com · A lost response never triggers blind reposting

V10A / V10B · [Research and provider decisions](REVIEW-10.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md) · SP26 · Replay a late mark after clear and a duplicate correction. Expect one draft, no booking and no assertion that the caller heard the offer.

## Companion files
[Manual and Agentic comparison](./CRM.md) · [CRM matrix](crm/features.csv) · [Browse the module cards](./MODULES.md) · [Feature matrix](modules.csv) · [Sprint register](sprints/delivery.csv) · [Atomic commit plan](sprints/atomic-commits.csv) · [Case assignments](sprints/requirements.csv) · [421 design mappings](platforms.csv) · [Study decisions](research/full-text-map.csv) · [25 action checks](provider-checks.csv)

## Referenced from
[Provider evidence and review routes](PROVIDER-REVIEW.md) · [Reading progress and sprint decisions](REVIEW.md) · [S023 · From Producing to Validating: How AI Is Deskilling Freelancers](research/FT023.md) · [S127 · CausalML: Python Package for Causal Machine Learning](research/FT127.md) · [S202 · Dynamic Authorization for Knowledge-Base Agents in 6G](research/FT202.md) · [S216 · BizChat: Scaffolding AI-Powered Business Planning for Small Business Owners Across Digital Skill Levels](research/FT216.md) · [S295 · Exploring the "Banality" of Deception in Generative AI](research/FT295.md) · [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](research/FT126.md) · [S272 · DeepTrans Studio: Turning Expert Interventions into Shared Team Knowledge in Agentic Translation Workflows](research/FT272.md) · [S217 · Challenges in Supporting Exploratory Search through Voice Assistants](research/FT217.md) · [S130 · Trust and Trustworthiness in Social Recommender Systems](research/FT130.md) · [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](research/FT038.md) · [S024 · Using the Tool That Replaces You: Generative AI and the Adoption Bind among Bangladeshi Platform Freelancers](research/FT024.md) · [S015 · SPEAR: Five Principles for Interactive Human-Agent Alignment](research/FT015.md) · [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](research/FT221.md) · [S280 · The Integrator Advantage: Controlled Agentic AI for Small and Medium-Sized Companies](research/FT280.md) · [S101 · Abstractive Information Extraction from Scanned Invoices (AIESI) using End-to-end Sequential Approach](research/FT101.md) · [S122 · Guardrailed Uplift Targeting: A Causal Optimization Playbook for Marketing Strategy](research/FT122.md) · [S037 · Dual Script E2E framework for Multilingual and Code-Switching ASR](research/FT037.md) · [S044 · Balanced End-to-End Monolingual pre-training for Low-Resourced Indic Languages Code-Switching Speech Recognition](research/FT044.md) · [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](research/FT050.md) · [S055 · Telephony Voice Agent for Banking Services](research/FT055.md) · [S104 · KH-FUNSD: A Hierarchical and Fine-Grained Layout Analysis Dataset for Low-Resource Khmer Business Document](research/FT104.md) · [S123 · Enhancing Uplift Modeling in Multi-Treatment Marketing Campaigns: Leveraging Score Ranking and Calibration Techniques](research/FT123.md) · [S222 · A Hybrid Machine Learning Framework for Optimizing Crop Selection via Agronomic and Economic Forecasting](research/FT222.md) · [S171 · Quantixar: High-Performance Vector Data Management System](research/FT171.md) · [S220 · Exploring the Role of LLMs for Supporting Older Adults: Opportunities and Concerns](research/FT220.md) · [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](research/FT181.md) · [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](research/FT177.md) · [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](research/FT089.md) · [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](research/FT086.md) · [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](research/FT105.md) · [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](research/FT183.md) · [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](research/FT203.md) · [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](research/FT205.md) · [S267 · Task-Aware Delegation Cues for LLM Agents](research/FT267.md) · [S079 · Autonomous Deep Agent](research/FT079.md) · [S082 · Toward Super Agent System with Hybrid AI Routers](research/FT082.md) · [S159 · Semantic Conflict Model for Collaborative Data Structures](research/FT159.md) · [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](research/FT160.md) · [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](research/FT191.md) · [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](research/FT134.md) · [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](research/FT275.md) · [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](research/FT232.md) · [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](research/FT233.md) · [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](research/FT268.md) · [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](research/FT206.md) · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md) · [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](research/FT189.md) · [X01 · Review without false confidence](research/design/X01.md) · [X02 · Evidence before recall](research/design/X02.md) · [X03 · Creative agency](research/design/X03.md) · [X04 · Work that disappears from metrics](research/design/X04.md) · [X05 · Voice under uncertainty](research/design/X05.md) · [X06 · Authority across turns](research/design/X06.md) · [X07 · Money from imperfect documents](research/design/X07.md) · [X08 · Editing and correction history](research/design/X08.md) · [X09 · Attribution discipline](research/design/X09.md) · [X10 · Phase-aware recovery](research/design/X10.md) · [X11 · Conflict boundaries](research/design/X11.md) · [X12 · Measure before optimizing](research/design/X12.md) · [X13 · Review flags and drift](research/design/X13.md) · [X14 · Informed delegation](research/design/X14.md) · [X15 · Visible adoption cost](research/design/X15.md) · [SwytchFlow](../README.md) · [Current state](STATE.md) · [Documentation ownership and change control](DOCS.md) · [Product requirements document](PRD.md) · [SP01 · Local workspace](sprints/SP01.md) · [SP02 · Import and recovery](sprints/SP02.md) · [SP03 · Rates and contacts](sprints/SP03.md) · [SP04 · Enquiry and availability](sprints/SP04.md) · [SP05 · Quote and acceptance](sprints/SP05.md) · [SP06 · Commitments and delivery](sprints/SP06.md) · [SP07 · Offline closeout](sprints/SP07.md) · [SP08 · Bilingual evidence intake](sprints/SP08.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · [SP11 · Permitted lead sourcing](sprints/SP11.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · [SP15 · Time, series and scope](sprints/SP15.md) · [SP16 · Client review and continuity](sprints/SP16.md) · [SP17 · Source to creative draft](sprints/SP17.md) · [SP18 · Review and final export](sprints/SP18.md) · [SP19 · Destination control](sprints/SP19.md) · [SP20 · Community and repurposing](sprints/SP20.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · [SP23 · Expenses and close](sprints/SP23.md) · [SP24 · Forecast and accountant handoff](sprints/SP24.md) · [SP25 · Voice notes and reception](sprints/SP25.md) · [SP26 · Live call handoff](sprints/SP26.md) · [SP27 · Support and renewal](sprints/SP27.md) · [SP28 · Shop operations](sprints/SP28.md) · [SP29 · Cross-profession validation](sprints/SP29.md) · [SP30 · Operational cost and reporting](sprints/SP30.md) · [SP31 · Incidents and disaster recovery](sprints/SP31.md) · [SP32 · Exit and public release](sprints/SP32.md) · [Delivery plan and build status](PLAN.md)
