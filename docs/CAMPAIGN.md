# Campaigns from brief to collected revenue

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

See [Priority integration checks](CAPABILITY-CHECKS.md) for method identifiers, limits and acceptance cases.

## One pilot
A solo editor wants three qualified enquiries for a video package. Set a target, approved audience, offer, currency, timezone, maximum spend and end date. Compare organic Instagram with one paid Meta campaign. Begin with a local draft and imported example metrics. No ad account is needed to rehearse the plan.

## One workflow with two controls
Manual displays the brief, placements, content preview, destination, exclusions, schedule and cost. Agentic asks for missing inputs and proposes the same saved revision. Editing dates, destination, creative, scope or spend voids approval. Publishing a post, boosting it, sharing a customer list and increasing budget are different effects. Never infer a paid action from “promote this”.

## Campaign lifecycle
Draft → eligible → approved for staging → staged paused → explicitly approved for launch → active → paused or ended → reconciled. Rejected creative returns to a new draft. Unsupported paused staging stays local. An unknown acknowledgement freezes changes until read-back. Separate each placement so a failed channel never republishes a successful one. Deleting remote objects is outside scope.
- Meta first · Map campaign, ad set, creative and ad separately. Require verified page, business, account, placement and asset permissions. Treat Facebook and Instagram placements separately from Instagram publishing and WhatsApp messaging. [Meta Marketing API](https://developers.facebook.com/documentation/ads-commerce/marketing-api)
- Google second · Preserve native campaign types and shared budgets. Block edits to a shared budget unless all affected campaigns are disclosed and approved. [Google campaign budgets](https://developers.google.com/google-ads/api/docs/campaigns/budgets/overview)
- Later · Evaluate LinkedIn, YouTube, Reddit, X, Threads, Buffer and Typefully by purpose. Never infer ad buying from posting, or inbound messages from publishing. TikTok, Pinterest, Snapchat and Cashfree remain requests without an exact standalone entry in this snapshot. Investigate parent libraries before drawing conclusions.

## Spending safeguards
Start with zero autonomous spend. For a ₹6,000 pilot, reserve ₹4,000 for Meta and ₹2,000 for Google in one transaction. A second ₹500 allocation fails. Reservations cover outstanding exposure, including delayed reports. Record taxes and platform charges separately and block activation if all-in exposure cannot be bounded. Require an enforceable provider limit, verified pause, read-back and authorized stop policy. Local counters cannot guarantee an external spending ceiling. A dashboard pause request is pending until confirmed. If uncertain, stop new writes, alert the owner and provide native account recovery instructions.

## Measurement
Use opaque campaign references in landing links. Connect an inquiry to a party only with appropriate authority. Keep anonymous results aggregated. Do not upload customer lists by default. Report impressions, clicks, qualified leads, accepted deals, cash collected, refunds, fees and ad spend separately. Show conversion window, data freshness and unmatched outcomes. For ₹3,000 spend, 12 qualified leads and ₹9,000 attributed receipts less ₹1,000 refunded, show ₹250 per qualified lead and 2.67× net receipts per ad rupee. This is neither profit nor evidence of causal lift. [S127 · CausalML: Python Package for Causal Machine Learning](research/FT127.md)

## Referenced from
[The plan in one minute](BRIEF.md) · [All 421 provider names](PROVIDERS.md) · [CRM connections and payment choices](INTEGRATIONS.md) · [SwytchFlow](../README.md) · [Current state](STATE.md) · [Product requirements document](PRD.md) · [Sprint-wise development plan](SPRINTS.md) · [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP19 · Destination control](sprints/SP19.md) · [SP20 · Community and repurposing](sprints/SP20.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP30 · Operational cost and reporting](sprints/SP30.md) · [SP31 · Incidents and disaster recovery](sprints/SP31.md) · [Delivery plan and build status](PLAN.md) · [Acquisition and customer relationships](CRM.md) · [High-level design](architecture/HLD.md) · [Low-level design](architecture/LLD.md) · [Database schema guide](database/README.md)
