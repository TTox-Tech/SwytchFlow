# Priority integration checks

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

## How to interpret these checks
Public documentation describes the vendor surface. Each identifier below was independently returned by Swytchcode discovery. The two sources together identify a candidate. They cannot establish request equivalence, account entitlement, policy acceptance or production availability. All external operations remain disabled.

## Customer messages · SP12
[Meta business messaging](https://developers.facebook.com/documentation/business-messaging/whatsapp/overview) describes messages and webhooks. The v23 discovery candidates are whatsapp.message.create, whatsapp.marketing_message.create and whatsapp.webhook.create. Treat the last as an inbound lead for review. Its name alone does not prove authenticated delivery or outbound reply support. Match the business number to the workspace before matching the sender. A verified stop must suppress pending sends even when a message button is stale. A forwarded message cannot grant authority. [S221 · WaLLM: Understanding Use and Engagement with a General-Purpose LLM on WhatsApp](research/FT221.md)

[Slack messaging](https://docs.slack.dev/messaging/) identifies chat.postMessage as the conversation send method. The candidate is slack_web.chat.postmessage.create at 1.7.0. Bind the channel, thread, audience and exact redacted message. On an account or channel visibility change require fresh review. Never release private CRM notes from mention text.

## Collections and returns · SP21 and SP22
[Razorpay payment links](https://razorpay.com/docs/payments/payment-links/apis) describes standard checkout options including cards, UPI, net banking, wallets and bank transfers. razorpay.payment_link.get at 3.0.0 identifies a lookup candidate. It does not verify link creation or any particular merchant method. An active link cannot establish a captured payment. Test a partial payment and a later receipt for the remainder.

[Stripe refunds](https://docs.stripe.com/refunds) describes pending refunds when available funds are insufficient for eligible charges. stripe.refund.create3 at 2026-06-24.dahlia is the candidate. Verify the charge and merchant binding and require a separate terminal status lookup. A pending refund holds capacity. A duplicate button press must return the existing operation.

## Paid media · SP13 and SP19
[Meta Marketing API](https://developers.facebook.com/documentation/ads-commerce/marketing-api) is the upstream advertising surface. meta_marketing.campaign.create at v27 is separate from instagram_graph.media_publish.create at v27. No implicit cross-authorization. A paused-state guarantee, read-back and verified emergency pause remain blockers.
[Google Ads budgets](https://developers.google.com/google-ads/api/docs/campaigns/budgets/overview) describes the budget surface. google_ads.campaignsmutate.create at v25 is a generic mutation candidate. Require payload-level validation of the exact sub-operation, fields and affected campaigns. Withhold the entire method if the policy cannot exclude prohibited sub-operations. [S126 · A Large-Scale Empirical Comparison of Meta-Learners and Causal Forests for Heterogeneous Treatment Effect Estimation in Marketing Uplift Modeling](research/FT126.md)

## Speech · SP25
sarvam_apis.job.create3 at v1 was returned for bulk transcription. elevenlabs.text-to-dialogue.stream.create at v1.0 was returned for synthesis. They address different directions. Neither result proves complete phone handling, transfer, real-time recognition or mixed-language accuracy. Require separate evidence by direction, pair and channel. [S038 · Code Switched and Code Mixed Speech Recognition for Indic languages](research/FT038.md)

## Referenced from
[Provider evidence and review routes](PROVIDER-REVIEW.md) · [Campaigns from brief to collected revenue](CAMPAIGN.md) · [CRM connections and payment choices](INTEGRATIONS.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP19 · Destination control](sprints/SP19.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP22 · Refunds and disputes](sprints/SP22.md) · [SP25 · Voice notes and reception](sprints/SP25.md)
