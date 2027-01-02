# App connections: how each one works

Research from 28 December 2026 for Gmail, Calendar, Slack, payments and WhatsApp. Social platforms
are in [CREATOR-OS.md](CREATOR-OS.md). Pages were read as extracts, some of them stored copies up to
two months old. This is engineering input, not legal advice.

Every write goes through the outbox. A person approves the exact text, the app saves "sending", then
calls the provider once.

## If the answer is lost

| App | What the provider offers | What we do |
|---|---|---|
| Google Calendar | The caller may [set the event id](https://developers.google.com/calendar/v3/reference/events/insert) | Use the draft id, then look the event up |
| Gmail | No duplicate key found | Never resend. Show "not sure" and ask the person to check Sent |
| Stripe | [Idempotency key](https://docs.stripe.com/api/idempotent_requests), kept at least 24 hours | Use it, and put the draft id in the metadata |
| Razorpay | [`reference_id`](https://razorpay.com/docs/api/payments/payment-links/create-standard.md) must be unique, up to 40 characters | Use the draft id. A repeat is refused |
| Slack | [Duplicates not explained](https://docs.slack.dev/reference/methods/chat.postMessage/) | Never resend. Show "not sure" |

Swytchcode makes a [new key for every `exec`](https://docs.swytchcode.com/guides/idempotency/). It
protects its own retries, not a second call from us. Our outbox must stop the second call.

## Google

- `gmail.send` is a sensitive permission. Reading mail and `gmail.compose` are
  [restricted](https://developers.google.com/workspace/gmail/api/auth/scopes?authuser=0), with a
  heavier review. Proposal: ask for sending only. Reading replies comes later.
- An unverified app can take [100 new users in its whole life](https://support.google.com/cloud/answer/15549945?authuser=7).
  In testing status, sign-ins end after 7 days. A public launch needs a verified app.
- For Calendar, the approval screen says whether guests get an email.

## Slack

- `chat:write` is enough to post. The app must be added to private channels.
- About [one message a second](https://docs.slack.dev/apis/web-api/rate-limits/) per channel.
- Proposal: post only in the beta, no reading of channels.

## Payments

- Stripe can make a [link in one call](https://docs.stripe.com/api/payment-link/create) and limit it
  to one payment.
- Stripe uses one address for test and live, and [the key decides](https://docs.swytchcode.com/cli/sandbox-and-production/).
  The beta refuses any key that is not a test key.
- Razorpay test mode has no UPI and allows 30 links. Amounts are in paise, minimum 100.
- Razorpay's own SMS and email are switched off, so the customer gets only the approved message.
- No way to receive webhooks was found in Swytchcode's documents. The app checks a payment when the
  person opens the deal or refreshes.

## WhatsApp

- Since 1 October 2026 [replies are paid](https://developers.facebook.com/documentation/business-messaging/whatsapp/pricing)
  after 1,000 free service messages per number a month.
- Free text works within 24 hours of the customer's last message. After that, a template is needed.
- Incoming messages need a server that is always on, so this waits for Sprint 21.

## The assistant and tricky messages

- Hermes can be [limited to named tools](https://hermesagent.com/docs/reference/mcp-config-reference).
  Our profile allows only the CRM tools. None of them can approve, send or remove.
- It never gets Swytchcode's own tools.
- Studies point the same way: [confirmation helps but people miss things](https://arxiv.org/html/2506.08837v3),
  [too many questions tire people](https://arxiv.org/pdf/2503.18813), and
  [fixed rules outside the model](https://arxiv.org/pdf/2511.15203v1) are the main guard.
- The recipient always comes from the saved contact, never from text the assistant read.
- Notes, imported cells and pasted emails are untrusted text.

## Rules by country

| Place | Rule | What the app needs |
|---|---|---|
| US | [CAN-SPAM](https://www.ftc.gov/business-guidance/resources/can-spam-act-compliance-guide-business) covers business mail: postal address and opt-out, honoured in 10 business days | Address and opt-out line |
| UK | [Companies can be emailed](https://ico.org.uk/for-organisations/direct-marketing-and-privacy-and-electronic-communications/business-to-business-marketing/) without consent. Sole traders need consent or the soft opt-in | Company or individual field, and a consent note |
| India | [Main data protection duties](https://www.brb-legal.com/insights/dpdp-rules-2025-what-applies-when.html) start on 13 May 2027 | Permanent erase and export before then |

## Gmail method discovery on 29 December 2026

The public registry listed `gmail.user.send.create1` for a new message and
`gmail.user.send.create` for a saved draft. Only the former fits local drafts.
The CLI needs registry sign-in to fetch the method definition. Keep the policy
closed until the route, actual permissions and sender are verified.

The new-message parser checks for a 2xx status and a single message ID before
discarding the envelope. It treats ambiguous success as unknown. Use a single
attempt and never retry an uncertain send. The live envelope is still unverified.
See [Google's send endpoint](https://developers.google.com/workspace/gmail/api/reference/rest/v1/users.messages/send).

## Not checked yet

The installed method definitions, the Google permissions its Gmail connection asks for, WhatsApp prices
per country, and Stripe and Razorpay test keys through Swytchcode.

## First desktop setup

Settings checks the installed helper and account. The owner chooses browser login.
A missing tool can be downloaded from npm after a click. Release builds and the
repair command share scripts/swy-pins.json. The system browser holds the sign-in.
Swytchcode sign-in alone gives no access to Gmail, Salesforce or SAP.

## Enterprise contact files

Apps opens the local importer for Salesforce Contacts and SAP S/4HANA person rows.
Review the field mapping and the proposed counts before saving. A Salesforce
HasOptedOutOfEmail flag maps to a conservative contact block. If filling existing
records is off, matching existing people stay untouched. For SAP use a person file
with an email column joined by the source administrator. OrganizationBPName1
can label the company. Source IDs are not email addresses or merge keys.
No tenant connection is configured yet.

Before enabling a live route, bind the organisation and account to the selected
workspace. Start with a Salesforce test organisation and an SAP test system.
Use a fixed approved host, minimum read permissions and a preview of the selected
fields. Keep tenant IDs separate and stop on a workspace change. Confirm the API
version, pagination, limits, revocation and stable record IDs against each system.
Any later external change needs an outbox review and a provider receipt.
