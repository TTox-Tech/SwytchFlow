# Research and provider decisions

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

[Reading progress and sprint decisions](REVIEW.md) · Full-text ledger     [Provider evidence and review routes](PROVIDER-REVIEW.md) · Initial catalog     [Provider checks and open decisions](PROVIDER-CHECKS-09.md) · Earlier checks     [Proposed database changes and migration checks](database/PROPOSALS.md) · Schema amendments

22 additional full texts. 47 of 299 reviewed across 304 pages. 252 pending including two previously excluded during screening. Design proposals only. No implementation or external action.

## Decisions to review
- Contact import · Shared addresses and similar names create candidates. Confirm the pair before joining history. Existing opt-outs stay effective.
- Proposal review · A source must substantiate the exact amount, customer or commitment. A simulated reaction cannot become a testimonial.
- Continuity · Save the page and its checkpoint together. If access changes, stop showing affected material immediately. Rebuild a fresh projection before declaring it current.

## New reading notes
- [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md) · [SP26 · Live call handoff](sprints/SP26.md) · Let callers correct a date or amount mid-sentence. Never interpret a short acknowledgement or silence as approval. Offer a human handoff if speech cannot be interrupted reliably.
- [S079 · Autonomous Deep Agent](research/FT079.md) · [SP06 · Commitments and delivery](sprints/SP06.md) · When a client changes the brief, show which commitments need review, which work stands and which actions already happened. Offer pause and resume.
- [S082 · Toward Super Agent System with Hybrid AI Routers](research/FT082.md) · [SP06 · Commitments and delivery](sprints/SP06.md) · Offer manual completion when the chosen agent is offline. Disclose the processing destination and estimated cost before any optional route change.
- [S086 · PersonaCite: VoC-Grounded Interviewable Agentic Synthetic AI Personas for Verifiable User and Design Research](research/FT086.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · Separate what the customer said, the proposed interpretation and unanswered questions. Never turn simulated reactions into endorsements.
- [S089 · Persistent and Conversational Multi-Method Explainability for Trustworthy Financial AI](research/FT089.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · Show source links for each amount, date and promised result. Let a reviewer inspect disagreements and explicitly remove unsupported claims from the draft.
- [S105 · A Span Extraction Approach for Information Extraction on Visually-Rich Documents](research/FT105.md) · [SP08 · Bilingual evidence intake](sprints/SP08.md) · Review every extracted line item alongside its source. Show estimated highlights and unresolved rare fields.
- [S134 · Measuring Commonality in Recommendation of Cultural Content: Recommender Systems to Enhance Cultural Citizenship](research/FT134.md) · [SP11 · Permitted lead sourcing](sprints/SP11.md) · Show which lead sources have received no review even when conversion among reviewed leads looks strong. Do not infer sensitive categories from profiles.
- [S159 · Semantic Conflict Model for Collaborative Data Structures](research/FT159.md) · [SP16 · Client review and continuity](sprints/SP16.md) · Show why two edits conflict even if they changed different fields. Keep both offline drafts and offer a reviewed resolution.
- [S160 · A framework to reason about consistency and atomicity guarantees in a sparsely-connected, partially-replicated peer-to-peer system](research/FT160.md) · [SP16 · Client review and continuity](sprints/SP16.md) · Distinguish a saved local draft from a complete shared revision. A partial view cannot confirm settlement or approval.
- [S177 · Building Scalable AI-Powered Applications with Cloud Databases: Architectures, Best Practices and Performance Considerations](research/FT177.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · For remembered facts show the source and last confirmation. Offer manual lookup when a search result is stale or absent.
- [S181 · Record Deduplication for Entity Distribution Modeling in ASR Transcripts](research/FT181.md) · [SP03 · Rates and contacts](sprints/SP03.md) · Present possible duplicates with matching and conflicting fields. Let a reviewer link, keep separate or undo a link without losing either timeline.
- [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](research/FT183.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · A dispute warning opens an evidence review with the real response deadline. Never accuse a customer or reject a refund from a score.
- [S189 · Temporal Knowledge Distillation for Time-Sensitive Financial Services Applications](research/FT189.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · Show unresolved payment flags as pending review. Keep the dispute deadline visible independently of score. A flag cannot initiate a refund or dispute.
- [S191 · Introducing DeepBalance: Random Deep Belief Network Ensembles to Address Class Imbalance](research/FT191.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · Show confirmed outcomes, unresolved cases and reviewer workload separately. Overall accuracy cannot justify a fraud label.
- [S203 · Hierarchical Role-Based Access Control with Homomorphic Encryption for Database as a Service](research/FT203.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · Show why a team member has access and what remains after revoking one grant. Never silently extend access to another client.
- [S205 · Evaluating Behavioral Context for Interpretable IAM Policy Risk Scoring in Cloud Environments](research/FT205.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · Display effective permissions and review urgency separately. Explain why a grant needs attention and when supporting events were last seen.
- [S206 · LLMAC: A Global and Explainable Access Control Framework with Large Language Model](research/FT206.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · After a membership change, explain which action is unavailable without exposing another client’s existence. Both modes must deny on the same facts.
- [S232 · Co-evolving Tracing and Fault Injection with Box of Pain](research/FT232.md) · [SP31 · Incidents and disaster recovery](sprints/SP31.md) · During an incident distinguish unsent, sent with unknown outcome and verified effects. Let the owner suspend new dispatch and inspect outstanding receipts.
- [S233 · EdgeProfiler: A Fast Profiling Framework for Lightweight LLMs on Edge Using Analytical Model](research/FT233.md) · [SP25 · Voice notes and reception](sprints/SP25.md) · Before local voice-note analysis, distinguish model storage from operating memory. Keep manual note entry available when resources are insufficient.
- [S267 · Task-Aware Delegation Cues for LLM Agents](research/FT267.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · Before an invitation, show the task, assignee, included assets, uncertainty and reviewer. Let the person correct or cancel without sending anything.
- [S268 · From Human-Human Collaboration to Human-Agent Collaboration: A Vision, Design Philosophy, and an Empirical Framework for Achieving Successful Partnerships Between Humans and LLM Agents](research/FT268.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · Let a subcontractor see the agreed brief, who owns the next step and what changed while away. Keep internal pricing and private discussions out of that view.
- [S275 · Fearless Concurrency? Understanding Concurrent Programming Safety in Real-World Rust Software](research/FT275.md) · [SP18 · Review and final export](sprints/SP18.md) · Show cancel requested until the export worker acknowledges or recovery determines its status. Preserve the last usable output.

## Catalog identity audit
The original general queries contained 529 distinct primary library UUIDs. 371 filters returned one library, 40 returned several, 8 returned none and 2 were unresolved. 0 primary IDs appeared under multiple names. The audit uses the primary library_uuid only. A single library can still be the wrong product. Keep all 61 earlier attribution reviews open until method ownership is documented.

## Twenty additional action checks
Anonymous Swytchcode 2.28.5 discovery, up to ten results per query. Nine candidate summaries match a narrow operation. Ten partial matches lack a required field, transport or lookup. One returned the wrong product. Prior filter names in the CSV come from matching primary library IDs. An unseen ID means the general search did not return that library. Ranking cannot authorize a method.

For each row, inspect the exact request and response schema, scopes, cost and account eligibility. Require a policy fixture and controlled replay before enabling anything. Public documentation concerns upstream behavior only. All acceptance examples remain unexecuted.

## P01 · HubSpot · partial
search CRM contacts by email address → hubspot_crm_contacts.crm.search.create (v3). [HubSpot contact identifiers](https://developers.hubspot.com/docs/api-reference/crm-contacts-v3/guide) · HubSpot documents email as an identifier in specified contact operations. Confirm the search filter separately.

Require the email filter contract and inspect all candidates. [SP03 · Rates and contacts](sprints/SP03.md) · Shared address gives two candidates and no automatic link.

## P02 · Close CRM · partial
find contact by email → close.contact.get (3.1.0). [Close single contact lookup](https://developer.close.com/api/resources/contacts) · A single-contact fetch is documented. It does not settle email discovery.

Never pass an address as an external ID. [SP03 · Rates and contacts](sprints/SP03.md) · Email alone leaves lookup pending.

## P03 · Google Calendar · partial
list calendar events incremental sync → calendar.event.get (v3). [Calendar token invalidation](https://developers.google.com/workspace/calendar/api/guides/sync) · An invalidated sync token can return 410 and require a fresh full sync.

On invalid sync token start a fresh generation, keeping local bookings. [SP12 · First governed message](sprints/SP12.md) · A 410 response cannot make old slots available.

## P04 · Google Drive · candidate
list changes startPageToken → drive.change.list (v3). [Drive change pagination](https://developers.google.com/workspace/drive/api/reference/rest/v3/changes/list) · The next baseline appears at the end of the change list.

Promote newStartPageToken only after the final page commits. [SP17 · Source to creative draft](sprints/SP17.md) · Crash on page two resumes without duplicating media.

## P05 · Dropbox · mismatch
list folder continue cursor → hellosign_v1.member.get (1.0.0). [Dropbox folder continuation](https://developers.dropbox.com/dbx-file-access-guide) · Folder listing continues with a cursor. The selected catalog result concerns team membership.

Reject the team membership result for folder continuation. [SP17 · Source to creative draft](sprints/SP17.md) · No signature-service method can enumerate a folder.

## P06 · Slack · candidate
list replies to conversation thread → slack_web.conversations.reply.list (1.7.0). [Slack reply cursor](https://docs.slack.dev/reference/methods/conversations.replies/) · Thread replies support cursor pagination.

Follow next_cursor and deduplicate the thread root. [SP12 · First governed message](sprints/SP12.md) · An overlapping page yields one copy per message.

## P07 · Telegram · partial
get updates offset → telegram_v5_0.getupdate.create (1.0.0). [Telegram confirmation semantics](https://core.telegram.org/bots/api#getupdates) · A higher offset confirms older updates. Verify this parameter on the governed method.

Advance offset only beyond a durably handled response in a single consumer. [SP12 · First governed message](sprints/SP12.md) · Crash before commit leaves the old offset for replay.

## P08 · zendesk · candidate
list ticket comments → support.ticket.comments.get (v1.0.0). [Zendesk comment visibility](https://developer.zendesk.com/api-reference/ticketing/tickets/ticket_comments/) · Comments can be private or public.

Treat missing visibility as restricted before indexing. [SP27 · Support and renewal](sprints/SP27.md) · A private note appears in neither export nor reply context.

## P09 · Front · candidate
list conversation messages → front_core.conversation.messages.get (1.0.0). [Front order and read scope](https://dev.frontapp.com/reference/list-conversation-messages) · Conversation messages arrive newest first and require messages:read.

Deduplicate by message ID and sort by event time with ID tie break. [SP12 · First governed message](sprints/SP12.md) · Newest-first pages replay into one stable timeline.

## P10 · Buffer · partial
list scheduled posts → bufferapp.profile.pendingmediaTypeExtension.get (v1). [Buffer post lifecycle](https://developers.buffer.com/guides/posts-and-scheduling.html) · The current guide separates dueAt and status. Confirm compatibility with the older catalog shape.

Require a specific publication instant and zone. [SP19 · Destination control](sprints/SP19.md) · An undated queue item cannot enter the confirmed calendar.

## P11 · Meta · partial
get campaign effective status → meta_marketing.resource.execute20 (v27). [Meta campaign effective status](https://developers.facebook.com/docs/marketing-api/reference/ad-campaign-group/) · The campaign resource exposes effective_status. Check whether the governed method returns it.

Require the effective field on the same account and campaign. [SP13 · Retention and attribution](sprints/SP13.md) · Missing field never confirms a pause.

## P12 · PayPal · candidate
get dispute details → disputes.customer.disputes.get (1.0). [PayPal dispute details](https://developer.paypal.com/docs/api/customer-disputes/v1/) · Dispute details are retrieved by case ID.

Reconcile the provider case ID before proposing a response. [SP22 · Refunds and disputes](sprints/SP22.md) · A changed case invalidates the prepared reply.

## P13 · Adyen · partial
get payment details → adyen_checkout.session.get (v72). [Adyen capture events](https://docs.adyen.com/development-resources/webhooks/webhook-types/) · Capture events can carry the original payment reference. Automatic captures do not send this event by default, so require another confirmed observation where needed.

Reject a session response as capture proof. [SP21 · Invoices and collections](sprints/SP21.md) · Checkout success cannot mark an invoice paid.

## P14 · Square Payments · candidate
get refund by id → square.refund.get (2.0). [Square refund lookup](https://developer.squareup.com/reference/square/refunds-api/get-payment-refund) · A specific refund can be retrieved using its refund ID.

Match merchant, payment, amount and currency before transition. [SP22 · Refunds and disputes](sprints/SP22.md) · Duplicate observations release a reservation at most once.

## P15 · Recurly · candidate
list invoices → recurly_v3.invoice.list (v2021-02-25). [Recurly invoice listing](https://recurly.github.io/recurly-client-node/) · The upstream client exposes listInvoices. Verify the catalog version and filters before import.

Match site and invoice ID before comparing revisions. [SP21 · Invoices and collections](sprints/SP21.md) · Repeated import consumes no local invoice number.

## P16 · Google Analytics · candidate
run report → analyticsdata.v1beta.propertyrunReport.create (v1beta). [Analytics report pagination](https://developers.google.com/analytics/devguides/reporting/data/v1/rest/v1beta/properties/runReport) · Report offset counts rows from zero.

Freeze filters, date bounds and ordering for offset pages. [SP20 · Community and repurposing](sprints/SP20.md) · A changing row count flags an inconsistent report.

## P17 · WhatsApp · partial
get outbound message status → whatsapp.event.get (v23). [WhatsApp outgoing statuses](https://developers.facebook.com/documentation/business-messaging/whatsapp/webhooks/reference/messages) · Outgoing status notifications distinguish sent, delivered, read and failed. A failed event may omit contacts. Correlate by statuses.id.

Require matching sender and outbound message evidence. [SP12 · First governed message](sprints/SP12.md) · Unrelated history entry cannot mark delivered.

## P18 · Instagram · partial
container status_code FINISHED → instagram_graph.resource.execute4 (v27). [Instagram readiness](https://developers.facebook.com/docs/instagram-platform/instagram-api-with-facebook-login/content-publishing/) · FINISHED indicates readiness for publication. A distinct publication result is still required.

Require the container status contract. [SP19 · Destination control](sprints/SP19.md) · Media metadata cannot trigger publication.

## P19 · Sarvam ai · partial
streaming speech to text websocket → sarvam_apis.speech-to-text.create (v1). [Sarvam streaming recognition](https://docs.sarvam.ai/api/api-guides-tutorials/speech-to-text/streaming-api) · Streaming input uses a WebSocket. A transcription method summary leaves the transport unresolved.

Require streaming recognition and a final segment signal. [SP26 · Live call handoff](sprints/SP26.md) · A batch result cannot satisfy live interruption support.

## P20 · X.com · candidate
create post tweet → x_v2.tweet.create (2). [X post creation](https://docs.x.com/x-api/posts/create-post) · The upstream post operation also documents editing. Restrict the proposed action to creation.

Bind the draft revision and visibility to approval and reconcile ambiguous receipts. [SP19 · Destination control](sprints/SP19.md) · A lost response never triggers blind reposting.

## Review coverage by sprint
Each study is counted once against its current primary case. These counts indicate reading coverage only. The remaining list keeps both earlier exclusions visible. S036 was screened as unrelated and S239 as withdrawn. Neither supports a product claim.

- [SP01 · Local workspace](sprints/SP01.md) · 1 reviewed · 7 pending · 366 pages pending
- [SP02 · Import and recovery](sprints/SP02.md) · 1 reviewed · 14 pending · 251 pages pending
- [SP03 · Rates and contacts](sprints/SP03.md) · 1 reviewed · 4 pending · 99 pages pending
- [SP04 · Enquiry and availability](sprints/SP04.md) · 0 reviewed · 8 pending · 127 pages pending
- [SP06 · Commitments and delivery](sprints/SP06.md) · 2 reviewed · 11 pending · 395 pages pending
- [SP08 · Bilingual evidence intake](sprints/SP08.md) · 3 reviewed · 12 pending · 164 pages pending
- [SP09 · Source-backed proposals](sprints/SP09.md) · 4 reviewed · 60 pending · 1565 pages pending
- [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · 1 reviewed · 20 pending · 501 pages pending
- [SP11 · Permitted lead sourcing](sprints/SP11.md) · 2 reviewed · 5 pending · 126 pages pending
- [SP12 · First governed message](sprints/SP12.md) · 1 reviewed · 7 pending · 278 pages pending
- [SP13 · Retention and attribution](sprints/SP13.md) · 4 reviewed · 3 pending · 34 pages pending
- [SP14 · Scoped teams and hosting](sprints/SP14.md) · 7 reviewed · 9 pending · 198 pages pending
- [SP15 · Time, series and scope](sprints/SP15.md) · 2 reviewed · 13 pending · 297 pages pending
- [SP16 · Client review and continuity](sprints/SP16.md) · 6 reviewed · 8 pending · 145 pages pending
- [SP17 · Source to creative draft](sprints/SP17.md) · 0 reviewed · 15 pending · 308 pages pending
- [SP18 · Review and final export](sprints/SP18.md) · 1 reviewed · 2 pending · 79 pages pending
- [SP22 · Refunds and disputes](sprints/SP22.md) · 3 reviewed · 14 pending · 261 pages pending
- [SP25 · Voice notes and reception](sprints/SP25.md) · 5 reviewed · 17 pending · 454 pages pending
- [SP26 · Live call handoff](sprints/SP26.md) · 2 reviewed · 5 pending · 91 pages pending
- [SP30 · Operational cost and reporting](sprints/SP30.md) · 0 reviewed · 8 pending · 190 pages pending
- [SP31 · Incidents and disaster recovery](sprints/SP31.md) · 1 reviewed · 8 pending · 163 pages pending

## Follow-up within the ten partially matched libraries
Each search requested up to 20 results. Returned summaries remained insufficient to approve any method. The public CLI information command needs a configured project for deeper inspection. No account or project was initialized. Keep the previous observations.

[HubSpot search filters](https://developers.hubspot.com/docs/api-reference/search/guide), [Close contact listing](https://developer.close.com/api/resources/contacts/list) and [Calendar event synchronization](https://developers.google.com/workspace/calendar/api/v3/reference/events/list) describe upstream behavior. A response containing an email address does not establish that the operation accepts an email filter.
- P01 · hubspot_crm_contacts.crm.read.create · Verify email as a unique property on this exact batch method. Never request a merge.
- P02 · close.contact.list · Require a documented email filter. Stop if only unrestricted enumeration is offered.
- P03 · calendar.event.get · Inspect syncToken and nextSyncToken on the returned method.
- P07 · telegram_v5_0.getupdate.create · Require explicit offset control and a single delivery mode.
- P10 · bufferapp.profile.schedulesmediaTypeExtension.get · A profile schedule cannot confirm the time of an individual queued post.
- P11 · meta_marketing.resource.execute20 · Require the effective_status field with matching account and campaign IDs.
- P13 · adyen_checkout.session.get · Session status remains insufficient. Never invoke capture to check status.
- P17 · whatsapp.event.get · History lookup cannot validate an inbound callback. Require a correlated outgoing event.
- P18 · instagram_graph.resource.execute4 · Confirm the object is a processing container and returns status_code.
- P19 · sarvam_apis.stream.create · This streams synthesized output. Live recognition still lacks a verified catalog transport.

## Voice interruptions · [S047 · Full-Duplex-Bench: A Benchmark to Evaluate Full-duplex Spoken Dialogue Models on Turn-taking Capabilities](research/FT047.md) · [SP26 · Live call handoff](sprints/SP26.md)

Two additional upstream documentation checks. Neither proves a governed streaming method. Both stay disabled. P19 covers a separate transcription question.

- V10A · [Twilio Media Streams](https://www.twilio.com/docs/voice/media-streams/websocket-messages) can return a matching mark after playback or when buffered media is cleared. Require evidence for bidirectional media, clear and correlation through the governed connection. A one-way stream cannot provide this control.
- V10B · [ElevenLabs client events](https://elevenlabs.io/docs/eleven-agents/customization/events/client-events) describe a correction containing a truncated response after interruption. Require the governed adapter to correlate a correction with one turn. A text-to-speech operation alone cannot establish this.
- Fixture · A caller interrupts “Friday at five” after “Friday” and asks for Monday. Clear pending audio. Deliver an old mark followed by a duplicate correction. Show Monday as a draft pending confirmation. Preserve an uncertain playback status and never send a booking. If correlation is missing, transfer to manual review.

## Companion files
[20 actions](actions-10.csv) · [421 library checks](library-audit.csv) · [Full text mapping](research/full-text-map.csv) · [Remaining full texts](research/remaining-10.csv) · [10 scoped searches](library-followups.csv)

## Referenced from
[The plan in one minute](BRIEF.md) · [Provider checks and open decisions](PROVIDER-CHECKS-09.md) · [Provider evidence and review routes](PROVIDER-REVIEW.md) · [Proposed database changes and migration checks](database/PROPOSALS.md) · [Reading progress and sprint decisions](REVIEW.md) · [S183 · Generative Pretraining at Scale: Transformer-Based Encoding of Transactional Behavior for Fraud Detection](research/FT183.md) · [Current state](STATE.md) · [Product requirements document](PRD.md) · [Sprint-wise development plan](SPRINTS.md) · [SP03 · Rates and contacts](sprints/SP03.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP17 · Source to creative draft](sprints/SP17.md) · [SP19 · Destination control](sprints/SP19.md) · [SP20 · Community and repurposing](sprints/SP20.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · [SP26 · Live call handoff](sprints/SP26.md) · [SP27 · Support and renewal](sprints/SP27.md) · [Delivery plan and build status](PLAN.md) · [High-level design](architecture/HLD.md) · [Low-level design](architecture/LLD.md) · [Database schema guide](database/README.md)
