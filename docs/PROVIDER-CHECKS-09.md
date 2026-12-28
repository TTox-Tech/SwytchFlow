# Provider checks and open decisions

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

[Research and provider decisions](REVIEW-10.md) · Current review

[Provider evidence and review routes](PROVIDER-REVIEW.md) · Original 421 filters     [Reading progress and sprint decisions](REVIEW.md) · Full texts     [Proposed database changes and migration checks](database/PROPOSALS.md) · Proposed data model

25 follow-up queries across 24 filter names using Swytchcode CLI 2.28.5 and public discovery only. Eight returned empty lists and two failed. For 15 targeted queries, seven summaries matched the narrow action and eight described related actions. Search rank is local to a response. No new provider has passed account, policy, cost, entitlement or sandbox checks. All actions remain disabled.

## Unresolved discovery
ExchangeRate and Exchangerate failed again. Preserve both spellings pending a stable identity. OpenAI, Anthropic, Highspot, Amazon Bedrock, Ably, 1Password, Conjur and Datadog returned empty lists. Do not infer that the products lack APIs. Retry by verified library identifier and retain the failed observations. Never ask for a credential to make a search pass.

## What upstream documentation establishes
- [Google Ads campaign example](https://developers.google.com/google-ads/api/samples/update-campaign?hl=en) uses a status change. The generic catalog mutation still needs a field-level contract.
- [Sarvam streaming input](https://docs.sarvam.ai/api/api-guides-tutorials/speech-to-text/streaming-api) uses a WebSocket. The catalog stream.create result describes synthesis. Test each direction independently. See [S050 · FD-Bench: A Full-Duplex Benchmarking Pipeline Designed for Full Duplex Spoken Dialogue Systems](research/FT050.md) and [S055 · Telephony Voice Agent for Banking Services](research/FT055.md).
- [ElevenLabs tools](https://elevenlabs.io/docs/eleven-agents/customization/tools/system-tools) and [Retell capabilities](https://docs.retellai.com/general/introduction) describe transfers. [Twilio call updates](https://www.twilio.com/docs/voice/api/call-resource) describe redirecting an active call. Each needs evidence that a person accepted before ending the handoff.

- Q13–14 · [Razorpay links](https://razorpay.com/docs/api/payments/payment-links) and [payment lookup](https://razorpay.com/docs/api/payments/fetch-with-id/) describe distinct resources. A link cannot settle an invoice. Match payment evidence against the approved merchant and amount.
- Q15 and Q24 · [Stripe retrieval](https://docs.stripe.com/api/refunds/retrieve) and [PayPal refund lookup](https://developer.paypal.com/api/payments/v2) read a refund by ID. Unknown IDs go to reconciliation. Issuing a refund needs its own policy and approval.
- Q21 · [Google Calendar](https://developers.google.com/workspace/calendar/api/v3/reference/freebusy/query) can return a separate error for each calendar. A failed required calendar makes the interval unknown even if every successful response is free.
- Q22 · [Slack conversation information](https://docs.slack.dev/reference/methods/conversations.info/) describes a destination. Keep send permission and external audience review separate.
- Q25 · [YouTube video insertion](https://developers.google.com/youtube/data/reference/rest/v3/videos/insert) supports uploading. Require an explicit visibility choice and compare the returned [video state](https://developers.google.com/youtube/data/reference/rest/v3/videos?hl=en) with that choice before reporting release.

## Decisions by action
The linked CSV includes version, rank, query, design changes and proposed regression checks. A candidate matches the summary only. An adjacent result leaves the requested operation unresolved. A future check must inspect the exact request, response, scope and failure contract through Swytchcode before any controlled test.
- Meta · update campaign status PAUSED · adjacent · meta_marketing.resource.execute38 · [SP13 · Retention and attribution](sprints/SP13.md) · A stale active response leaves pause unconfirmed.
- Google Ads · pause campaign change status · adjacent · google_ads.campaignsmutate.create · [SP13 · Retention and attribution](sprints/SP13.md) · Wrong customer fails before any change.
- Razorpay · create standard payment link · candidate · razorpay.payment_link.create · [SP21 · Invoices and collections](sprints/SP21.md) · Timeout after creation cannot issue a second link.
- Razorpay · get payment captured status · candidate · razorpay.payment.get · [SP21 · Invoices and collections](sprints/SP21.md) · Authorized only stays unpaid and cannot invoke capture.
- Stripe · retrieve refund · candidate · stripe.refund.get4 · [SP22 · Refunds and disputes](sprints/SP22.md) · Two pending observations preserve a single reservation.
- Whatsapp · receive message status notification · adjacent · whatsapp.event.get · [SP12 · First governed message](sprints/SP12.md) · An inbound message cannot prove outbound delivery.
- Sarvam ai · stream speech recognition · adjacent · sarvam_apis.speech-to-text.create · [SP26 · Live call handoff](sprints/SP26.md) · Streaming speech output cannot satisfy a microphone test.
- ElevenLabs · transfer call to human · adjacent · elevenlabs.convai.registerCall.create · [SP26 · Live call handoff](sprints/SP26.md) · Registration alone never marks a person connected.
- Twilio · update call transfer · adjacent · twilio.2010-04-01.calls.create.1 · [SP26 · Live call handoff](sprints/SP26.md) · Destination busy returns to the caller with a fallback.
- Retell AI · transfer call · adjacent · retellai.get-call.get · [SP26 · Live call handoff](sprints/SP26.md) · An ended call cannot reopen as an accepted transfer.
- Google Calendar · check free busy · candidate · calendar.freebusy.create · [SP12 · First governed message](sprints/SP12.md) · A concurrent booking invalidates the slot.
- Slack · get conversation info · candidate · slack_web.conversations.info.list · [SP12 · First governed message](sprints/SP12.md) · A renamed channel in a different team cannot receive the draft.
- Instagram · check media container publishing status · adjacent · instagram_graph.resource.execute4 · [SP19 · Destination control](sprints/SP19.md) · A media lookup cannot advance an unknown container.
- PayPal · get refund details · candidate · payments.payment.refunds.get · [SP22 · Refunds and disputes](sprints/SP22.md) · A sandbox refund cannot release a production hold.
- YouTube · upload video · candidate · youtube.video.create · [SP19 · Destination control](sprints/SP19.md) · A private upload never marks a public campaign delivered.

## Companion files
[25 action checks](provider-checks.csv)

## Referenced from
[Research and provider decisions](REVIEW-10.md) · [The plan in one minute](BRIEF.md) · [Proposed database changes and migration checks](database/PROPOSALS.md) · [Current state](STATE.md) · [Product requirements document](PRD.md) · [Sprint-wise development plan](SPRINTS.md) · [SP02 · Import and recovery](sprints/SP02.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP19 · Destination control](sprints/SP19.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · [SP26 · Live call handoff](sprints/SP26.md) · [Delivery plan and build status](PLAN.md) · [High-level design](architecture/HLD.md) · [Low-level design](architecture/LLD.md) · [Database schema guide](database/README.md)
