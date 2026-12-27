# Provider evidence and review routes

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

[Research and provider decisions](REVIEW-10.md) · Current review

[Proposed database changes and migration checks](database/PROPOSALS.md) · Proposed schema and migration rules

See [Priority integration checks](CAPABILITY-CHECKS.md) for method identifiers, limits and acceptance cases.

## What was checked
419 of 421 named filters returned JSON. 411 filters have retained candidates. 3784 provider and method pairs cover 3756 distinct method IDs after combining the general survey with the earlier 16 targeted filters. Zero live approvals.

- 350 filters have at least one ID prefix or library matching the normalized label. This is a spelling check only.
- 61 have candidates whose identity needs review, including product aliases and adjacent libraries.
- 8 have no retained evidence and empty responses. 0 had only filtered results. 2 requests lack a usable response.
- 28 IDs appeared under multiple filters. Never merge tenant permissions or infer access from a repeated ID.

## Limits and next checks
Swytchcode 2.28.5 isolated public discovery. One query per named filter for “list search get records and account information”, requesting up to ten hits. Prior priority results are included by exact ID within each filter. Obvious destructive matches are filtered as a precaution. Every row stays disabled. Inspect each payload, verify actual provider and method identity, required scopes, commercial eligibility, quota, cost, fallback, replay semantics and sandbox receipts before implementation. Neither a match nor an empty result is a complete inventory. The local info command required a project and the bundle lookup required authentication. No personal login or live action used.

## Reading the matrix
The first export routes every name to a review sprint with five proposed design fields. Review routing is a product decision, independent of method availability. The second export holds exact discovery results. Search it by provider and canonical ID. SP29 keeps unassigned services outside the pilot. Shared infrastructure stays in [Small deployment and future expansion](DELIVERY7.md). Research ledger · [Reading progress and sprint decisions](REVIEW.md).

## Inference · SP09

AI21 · Amazon Bedrock · Anthropic · Azure Foundry · Baseten · Cohere · DeepL · DeepSeek · Fireworks · Gemini · Groq · Hugging Face · Jina · LangBase · Mistral · Ollama · OpenAI · OpenRouter · Replicate · TextCortex · Together

- [Product requirements document](PRD.md) · Keep local alternatives and disclose cost
- [High-level design](architecture/HLD.md) · Model gateway with minimal context
- [Low-level design](architecture/LLD.md) · Block unauthorized input before submission
- [Database schema guide](database/README.md) · purpose, spend hold and request digest
- [Sprint-wise development plan](SPRINTS.md) · Refusal leaves manual work available and no inference charge

[SP09 · Source-backed proposals](sprints/SP09.md)

## CRM import · SP11

Affinity · Aimfox · Airtable · Apollo · Attio · Clay · Close CRM · Data2CRM · ForceManager · GetProspect · Hginsights · Highspot · HubSpot · Leadfeeder · Salesflare · Salesforce · ZoomInfo

- [Product requirements document](PRD.md) · Review source and duplicates before qualification
- [High-level design](architecture/HLD.md) · Read-only staging
- [Low-level design](architecture/LLD.md) · Match source ID within account and preview every ambiguous association
- [Database schema guide](database/README.md) · party_id plus scoped external reference
- [Sprint-wise development plan](SPRINTS.md) · Replay one export and keep one identity with two consent histories

[SP11 · Permitted lead sourcing](sprints/SP11.md)

## Conversations · SP12

Ably · Beehiiv · Brevo · BulkSMS · Customer.io · D7 Networks · Discord · Esputnik · Front · Front Channel · Front Core · Gmail · Iterable · Klaviyo · MailerLite · Oracle Eloqua · Resend · SendFox · SendGrid · Slack · Telegram · Twilio · Whatsapp

- [Product requirements document](PRD.md) · Preserve channel and purpose for each reply
- [High-level design](architecture/HLD.md) · Thread router and consent service
- [Low-level design](architecture/LLD.md) · Verify latest inbound event before a follow-up
- [Database schema guide](database/README.md) · thread, message, inbox event key
- [Sprint-wise development plan](SPRINTS.md) · A late opt-out blocks a queued follow-up and repeated receipts create one event

[SP12 · First governed message](sprints/SP12.md)

## Ad measurement · SP13

Adyntel · Ahrefs · Bing Webmasters · Bitly · Botify · Dodo Analytics · Fathom Analytics · Google Ads · Google Analytics · LinkedIn · Meta

- [Product requirements document](PRD.md) · Split audience, observed response and cash
- [High-level design](architecture/HLD.md) · Read-only reporting before staging
- [Low-level design](architecture/LLD.md) · Reject an unknown outcome or ambiguous currency
- [Database schema guide](database/README.md) · target, window, metric revision
- [Sprint-wise development plan](SPRINTS.md) · A visit does not become a paid conversion. Paid writes remain locked

[SP13 · Retention and attribution](sprints/SP13.md)

## Identity · SP14

1Password · Auth0 · Conjur · Credas · FusionAuth · Keycloak · Onfido · Ory Hydra · Ory Keto · Ory Kratos · Ory Oathkeeper

- [Product requirements document](PRD.md) · Scoped invitations and revocation
- [High-level design](architecture/HLD.md) · Trusted identity boundary
- [Low-level design](architecture/LLD.md) · Recheck subject and audience on use
- [Database schema guide](database/README.md) · membership, grant, revision
- [Sprint-wise development plan](SPRINTS.md) · Revoke one project while a supplier task waits. Deny its access

[SP14 · Scoped teams and hosting](sprints/SP14.md)

## Team coordination · SP15

Aha! · Asana · Atlassian · Avaza · BambooHR · Basecamp · Confluence · Connecteam · DailyBot · Deel · Gusto · Jira · Notion · Slite · Todoist · monday.com

- [Product requirements document](PRD.md) · Link tasks and owners explicitly
- [High-level design](architecture/HLD.md) · Project adapter
- [Low-level design](architecture/LLD.md) · Check assignment version before proposing handover
- [Database schema guide](database/README.md) · task, assignee, source revision
- [Sprint-wise development plan](SPRINTS.md) · A changed remote owner triggers review instead of silent reassignment

[SP15 · Time, series and scope](sprints/SP15.md)

## Meetings · SP16

Acuity Scheduling · Cal.com · CalendarHero · Calendly · Daily Video · Google Calendar · Google Meet · Zoom

- [Product requirements document](PRD.md) · Display zone and confirmed availability
- [High-level design](architecture/HLD.md) · Booking coordinator
- [Low-level design](architecture/LLD.md) · Verify hold expiry before confirmation
- [Database schema guide](database/README.md) · slot, timezone, remote revision
- [Sprint-wise development plan](SPRINTS.md) · A concurrent booking returns to selection with no notification

[SP16 · Client review and continuity](sprints/SP16.md)

## Creative assets · SP17

Adobe · Are.na · Autodesk · Brandfetch · Canva · Cloudinary · Deep Art Effects · Figma · Flickr · Freesound · Getty Images · Giphy · Heygen · Luma · Pexels · Unsplash

- [Product requirements document](PRD.md) · Inspect rights and origin
- [High-level design](architecture/HLD.md) · Local asset manifest
- [Low-level design](architecture/LLD.md) · Reject missing usage authority
- [Database schema guide](database/README.md) · origin, rights evidence, artifact revision
- [Sprint-wise development plan](SPRINTS.md) · One unlicensed asset blocks an external render

[SP17 · Source to creative draft](sprints/SP17.md)

## Files and documents · SP18

BoldSign · Box · Ceph Storage Cluster · Cloudmersive · Conversion Tools · DocuSign · Dropbox · Easy PDF Server · ExaVault · FormAPI · Google Docs · Google Drive · Google Sheets · Google Slides · HelloSign · Pdfless · doqs

- [Product requirements document](PRD.md) · Preview exact deliverable revision
- [High-level design](architecture/HLD.md) · Scoped file adapter
- [Low-level design](architecture/LLD.md) · Confirm digest and recipient before release
- [Database schema guide](database/README.md) · artifact, digest, grant
- [Sprint-wise development plan](SPRINTS.md) · An edited file invalidates the approved send

[SP18 · Review and final export](sprints/SP18.md)

## Social publishing · SP19

Art19 · Buffer · Discourse · Hacker News · Hubhopper · Instagram · Reddit · Threads · Typefully · X.com · YouTube

- [Product requirements document](PRD.md) · Preview each destination separately
- [High-level design](architecture/HLD.md) · Per-destination outbox
- [Low-level design](architecture/LLD.md) · Reconcile uncertain acknowledgements before retry
- [Database schema guide](database/README.md) · operation, destination, provider receipt
- [Sprint-wise development plan](SPRINTS.md) · One success and one timeout never republish the success

[SP19 · Destination control](sprints/SP19.md)

## Payment processing · SP21

Adyen · Afterpay · Airwallex · Alchemy Payments · BTCPay · BVNK · Blindpay · Chargebee · Dwolla · GoCardless · Klarna · Maxio · Mollie · Moov · Mural Pay · NMI · NowPayments · Paddle · PayPal · Paystack · Rapyd · Razorpay · Recurly · Square Payments · Stripe · Verifone · Zuora

- [Product requirements document](PRD.md) · Match merchant, method and amount
- [High-level design](architecture/HLD.md) · Payment state machine
- [Low-level design](architecture/LLD.md) · Check stable settlement evidence independently of link delivery
- [Database schema guide](database/README.md) · payment, allocation, settlement
- [Sprint-wise development plan](SPRINTS.md) · A repeated receipt cannot double credit the invoice. Check refunds independently at SP22

[SP21 · Invoices and collections](sprints/SP21.md)

## Accounts · SP23

Avalara · BigRedCloud · Bill · Billingo · Brex · Codat · Envoice · ExchangeRate · Exchangerate · FreeAgent · FreshBooks · Moneybird · Oracle Fusion · Ramp · SAP · Sage Intacct · Xero

- [Product requirements document](PRD.md) · Show period and currency
- [High-level design](architecture/HLD.md) · Evidence-backed ledger export
- [Low-level design](architecture/LLD.md) · Match source, currency and report cutoff
- [Database schema guide](database/README.md) · statement reference and period
- [Sprint-wise development plan](SPRINTS.md) · Unmatched rows remain visible and closed books stay unchanged

[SP23 · Expenses and close](sprints/SP23.md)

## Speech · SP25

AssemblyAI · Deepgram · ElevenLabs · Gladia · Gnani · Lmnt · Sarvam ai

- [Product requirements document](PRD.md) · Offer permissioned voice and text alternatives
- [High-level design](architecture/HLD.md) · Speech adapter outside the decision service
- [Low-level design](architecture/LLD.md) · Confirm critical fields against the original
- [Database schema guide](database/README.md) · source revision and confirmation
- [Sprint-wise development plan](SPRINTS.md) · Conflicting amounts hold the action regardless of average recognition accuracy

[SP25 · Voice notes and reception](sprints/SP25.md)

## Calls · SP26

Aircall · Call Control · CallFire · Retell AI · RingCentral · Telnyx

- [Product requirements document](PRD.md) · Hand off to a human
- [High-level design](architecture/HLD.md) · Call control state machine
- [Low-level design](architecture/LLD.md) · Verify speaker and control owner on every transition
- [Database schema guide](database/README.md) · call reference and control revision
- [Sprint-wise development plan](SPRINTS.md) · Transfer acknowledgement prevents a second automated reply

[SP26 · Live call handoff](sprints/SP26.md)

## Support · SP27

AI Customer Support Agent · Botsonic · FreshDesk · Intercom · Origami.chat · zendesk

- [Product requirements document](PRD.md) · Retain case context
- [High-level design](architecture/HLD.md) · Service queue
- [Low-level design](architecture/LLD.md) · Check ticket ownership before exposing notes
- [Database schema guide](database/README.md) · case and visibility scope
- [Sprint-wise development plan](SPRINTS.md) · Private comments never reach client views

[SP27 · Support and renewal](sprints/SP27.md)

## Commerce · SP28

Akeneo · Amazon SP E-Commerce · Amazon Selling Partner · Beezup · Big Commerce · Billbee · Fulfillment · Go UPC · Payhip · Shopify · Shopware Admin · Shopware Store · Whop

- [Product requirements document](PRD.md) · Reconcile orders and returns
- [High-level design](architecture/HLD.md) · Inventory boundary
- [Low-level design](architecture/LLD.md) · Reserve stock per location
- [Database schema guide](database/README.md) · external order key, item and location
- [Sprint-wise development plan](SPRINTS.md) · Competing buyers cannot reserve the same final unit

[SP28 · Shop operations](sprints/SP28.md)

## Scope review · SP29

AGCO Advanced Telemetry Solutions · Adafruit · Addepar · Addresszen · AgentQL · Algolia · Amadeus · Apideck · Apify · Apimatic · Appwrite · Aptos · Archive · Ashby · Aviator · Axesso · Azure · BBCi · BC Laws · Bandsintown · Benchling · Binance · Bintable · BitGo · Boss Insights · Bridge · Browserless · Browshot · BuiltWith · Bungie · ByAutomata · CNAB Online · Cenit · Channel4 · ChompThis · ChromaDB · Circl · Circle · ClearBank · Clever · ClickHouse · Climate Data API · Cloud Elements · Cloudflare · Clubhouse · CockroachDB · CodeSearch · Coinswitch · College Football Data · Color · Combell · ConfigCat · Confluent Kafka · Context.dev · Contribly · CreateOS · Crypto APIs · Cybrid · Cycat · DaniWeb · Data USA · Databricks · Daytona · Dev · Digital Linguistics · DigitalNZ · DigitalOcean · Directus · DriveWealth · Duffel · EOS Blockchain · ETSI · EVE Online Tech · Easy Flow · Elastic Cloud · Elasticsearch · ExtendsClass · FaceCheck · Faretrotter · Figshare · Finicity · Fire · Firebase · Fireblocks · Firecrawl · FreeTV · Fun Translations · Furkot · GetTheData · Google BigQuery · Google Cloud · Google Maps · Greenpeace · Greip · Groundhog Day · Handwrytten · Hasura · Highline Audio Streaming · Highways England · Hystruct · Image Charts · InfluxDB · Interzoid · Jev · Jigsawstack · LFG · Lightspark · Linode · Linq · Lithic · LlamaPay · MX · Mapbox · Marqeta · Matterport · Meilisearch · Metabase · Microsoft API · Microsoft Azure Resource Manager · Mintlify · Modern Treasury · MongoDB Atlas · NASA · Neon · Netlify · NewsData · NocoDB · OpenF1 · OpenSea · OpenWeather · Ops Library 2.0 · Oracle Cloud OCI · Paxos · Pier Finance · Pinecone · PlanetScale · Procore · Qdrant · ReadyRemit · Render · Revolut · Routefusion · Runpod · Salt Edge · Saperly · ScamShield · Scrapegraph · ScreenshotOne · Serply · Siemens · Snowflake · Stellar Disbursement Platform · Synctera · Tabstack · Temaro · Tidy · Tinyfish · Treezor · Turso · Typless · Unit · VerbAI · Vercel · Vibewright · Wachete · WeatherAPI · Weaviate · Yapily · afterbanks · apaleo · authentix · bunq · drchrono · ipstack

- [Product requirements document](PRD.md) · Keep hidden until a concrete business need exists
- [High-level design](architecture/HLD.md) · Registry only
- [Low-level design](architecture/LLD.md) · Identify relevant method, verify provider identity and define scope before adding an adapter
- [Database schema guide](database/README.md) · registry evidence only
- [Sprint-wise development plan](SPRINTS.md) · No product permission, billing or runtime dependency from listing alone

[SP29 · Cross-profession validation](sprints/SP29.md)

## Operations · SP30

Anchore · Apache Airflow · AppVeyor · Argo CD · Argo Workflows · BetterStack · Bitbucket · CircleCI · Datadog · Docker · Elmah · GitHub · GitLab · Grafana · Kubernetes · PagerDuty · Prometheus · Sentry · Uptime Robot · npm

- [Product requirements document](PRD.md) · Inspect operational health
- [High-level design](architecture/HLD.md) · Read-only observability
- [Low-level design](architecture/LLD.md) · Filter secrets before exporting diagnostics
- [Database schema guide](database/README.md) · component, release and incident reference
- [Sprint-wise development plan](SPRINTS.md) · A failing check cannot deploy or access customer content

[SP30 · Operational cost and reporting](sprints/SP30.md)

## Exception register
ExchangeRate and Exchangerate each returned a CLI discovery failure on repeat. Preserve both labels. Do not assume the cause, common ownership or a valid FX source. Keep currencies separate until a reviewed rate and timestamp exist.

1Password, Ably, Amazon Bedrock, Anthropic, Conjur, Datadog, Highspot and OpenAI returned empty arrays for both general and targeted queries. The inventory records the second query. These are unresolved capabilities. Multiple generic retries were necessary during registry congestion. This snapshot counts final results once per provider.

## How to review the next capability
Start from the user job. For a WhatsApp reminder inspect message type, business number, destination, purpose, approved template and consent at execution. For a campaign inspect the exact platform and ad account. Adjacent libraries returned for Google Ads and the Meta marketing alias demonstrate why normalized spelling is an inadequate authorization boundary. For a payment distinguish link, capture, settlement and refund. Require a scoped sandbox trace for each requested action. No evidence inherits from a sibling action.

## Companion files
[Provider inventory](platforms.csv) · [Candidate method IDs and versions](method-discovery.csv)

## Referenced from
[Research and provider decisions](REVIEW-10.md) · [The plan in one minute](BRIEF.md) · [Provider checks and open decisions](PROVIDER-CHECKS-09.md) · [All 421 provider names](PROVIDERS.md) · [CRM connections and payment choices](INTEGRATIONS.md) · [SwytchFlow](../README.md) · [Current state](STATE.md) · [Product requirements document](PRD.md) · [Sprint-wise development plan](SPRINTS.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · [SP11 · Permitted lead sourcing](sprints/SP11.md) · [SP12 · First governed message](sprints/SP12.md) · [SP13 · Retention and attribution](sprints/SP13.md) · [SP14 · Scoped teams and hosting](sprints/SP14.md) · [SP15 · Time, series and scope](sprints/SP15.md) · [SP16 · Client review and continuity](sprints/SP16.md) · [SP17 · Source to creative draft](sprints/SP17.md) · [SP18 · Review and final export](sprints/SP18.md) · [SP19 · Destination control](sprints/SP19.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP23 · Expenses and close](sprints/SP23.md) · [SP25 · Voice notes and reception](sprints/SP25.md) · [SP26 · Live call handoff](sprints/SP26.md) · [SP27 · Support and renewal](sprints/SP27.md) · [SP28 · Shop operations](sprints/SP28.md) · [SP29 · Cross-profession validation](sprints/SP29.md) · [SP30 · Operational cost and reporting](sprints/SP30.md) · [High-level design](architecture/HLD.md) · [Low-level design](architecture/LLD.md) · [Data dictionary and persistence](DATA-MODEL.md) · [Database schema guide](database/README.md)
