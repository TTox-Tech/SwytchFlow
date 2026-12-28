# CRM workflows by mode

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

Customer management · [Customer management from inquiry to renewal](DESIGN.md) · [CRM workflows by mode](WORKFLOWS.md) · [SwytchDrive reference and adaptation](REFERENCE.md) · [Ten product name candidates](NAMES.md)

38 proposed workflows across nine areas. Each links to the nearest existing case, candidate sprint and one relevant operation. A preview does not authorize execution. These links do not expand the pilot or imply complete API coverage.

## Setup and customization

CRM-01 · Choose a workspace · U001 · [SP01 · Local workspace](../sprints/SP01.md) · [API 00 · Portable workspace](../api/OP00.md) / setupWorkspace

- Manual · Choose Personal, Solo, Creator, Shop or Team and hide unused modules.
- Agentic · Describe your business. Review which modules and sample fields the agent proposes.
- Check · An individual can create a contact and reminder without a company, payment profile or model.

CRM-02 · Custom fields and layouts · U003 · [SP01 · Local workspace](../sprints/SP01.md) · [API 00 · Portable workspace](../api/OP00.md) / proposeLayout

- Manual · Add a typed field, visibility, required stage and display order.
- Agentic · Ask for shoot date and language on video deals. Inspect the proposed fields and usage preview.
- Check · A field type change with existing data requires a mapping preview. Hidden fields never appear in search snippets.

CRM-03 · Import and export · U004 · [SP02 · Import and recovery](../sprints/SP02.md) · [API 00 · Portable workspace](../api/OP00.md) / stageImport

- Manual · Map a CSV, review row errors and choose which records to import. Export an authorized subset.
- Agentic · Ask for a dry run, inspect duplicate suggestions and confirm only selected rows.
- Check · Replaying the same import preserves stable IDs. A rejected row shows a correction path.

CRM-04 · Filters, views and bulk work · U009 · [SP03 · Rates and contacts](../sprints/SP03.md) · [API 01 · Offline engagement](../api/OP01.md) / previewBatch

- Manual · Save a view by owner, tags, stage, city or due date. Select explicit records and preview bulk edits.
- Agentic · Ask for deals without a next step and propose assignment in batches.
- Check · Revalidate the exact set and revisions before changes. New matches are excluded. No bulk approval of unrelated effects.

## Customer identity and history

CRM-05 · People and companies · U009 · [SP03 · Rates and contacts](../sprints/SP03.md) · [API 01 · Offline engagement](../api/OP01.md) / createParty

- Manual · Open a person or company and attach multiple addresses, channels and relationship roles.
- Agentic · Ask who signs, who reviews and who pays. Resolve ambiguities before linking.
- Check · Two clients sharing a number must remain separate. A personal contact needs no business account.

CRM-06 · Customer 360 · U009 · [SP03 · Rates and contacts](../sprints/SP03.md) · [API 01 · Offline engagement](../api/OP01.md) / getTimeline

- Manual · Inspect the timeline of notes, messages, calls, offers, acceptance, invoices, work, tickets and preferences.
- Agentic · Ask what was promised and what is overdue. Open the evidence behind each summary.
- Check · Filter each record and derived total by role before composing the timeline. Redact private notes from client views.

CRM-07 · Duplicate review · U009 · [SP03 · Rates and contacts](../sprints/SP03.md) · [API 01 · Offline engagement](../api/OP01.md) / linkAlias

- Manual · Compare matching candidates side by side and select a canonical profile with reversible aliases.
- Agentic · Ask which entries could be the same buyer, review conflicting fields and confirm a link.
- Check · No automatic merge. Unlink restores the display without moving historical rights, agreements, balances or consent.

CRM-08 · Consent and preferences · U005 · [SP02 · Import and recovery](../sprints/SP02.md) · [API 00 · Portable workspace](../api/OP00.md) / recordConsent

- Manual · Choose allowed channels, language, contact hours and do-not-contact flags by purpose.
- Agentic · Ask which contacts may receive a renewal offer and why others are suppressed.
- Check · A revoked permission wins over a stale list. A marketing preference cannot grant recording consent.

## Lead capture and qualification

CRM-09 · Capture inquiries · U010 · [SP04 · Enquiry and availability](../sprints/SP04.md) · [API 01 · Offline engagement](../api/OP01.md) / createOpportunity

- Manual · Create a lead from a referral, form, business card, pasted message or authorized import.
- Agentic · Paste a mixed-language brief. Review source, service, amount and missing facts.
- Check · External form inputs are untrusted. Replays resolve to one source reference.

CRM-10 · Portfolio and referrals · U027 · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [API 01 · Offline engagement](../api/OP01.md) / exportManifest

- Manual · Select permitted work samples, track referral source and prepare a shareable introduction.
- Agentic · Ask for three relevant samples for a prospective client. Review rights and private details.
- Check · A missing release blocks publication. No harvesting, automatic outreach or invented testimonials.

CRM-11 · Routing and lead ownership · U028 · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [API 03 · Client acquisition](../api/OP03.md) / assignLead

- Manual · Assign a queue by territory, service, language or availability. Offer round robin within a team.
- Agentic · Ask to distribute unassigned leads. Preview each owner and their current load.
- Check · No new owner gains unrelated records. If nobody qualifies, leave a visible unassigned item.

CRM-12 · Qualification and scoring · U011 · [SP04 · Enquiry and availability](../sprints/SP04.md) · [API 01 · Offline engagement](../api/OP01.md) / qualifyLead

- Manual · Record fit, urgency, budget, authority, source and constraints. Review the score explanation.
- Agentic · Ask which leads need a response today and inspect the facts behind the ordering.
- Check · Missing budget stays unknown. The unranked list remains accessible. Scores confer no permissions.

CRM-13 · Convert a lead · U028 · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [API 03 · Client acquisition](../api/OP03.md) / convertLead

- Manual · Select an existing person or create one, choose the company if any, then open a linked deal.
- Agentic · Ask to convert a qualified inquiry. Review matches and any missing fields.
- Check · A retry returns the same conversion. The original source and interactions remain traceable.

## Deals and commercial terms

CRM-14 · Multiple pipelines · U028 · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [API 03 · Client acquisition](../api/OP03.md) / publishPipeline

- Manual · Set stages, entry criteria and optional fields for services, sponsorships or retail. Use list or board view.
- Agentic · Describe the sales cycle and review the proposed pipeline before activation.
- Check · Changing a pipeline must map existing stages without losing history. Preserve archived versions.

CRM-15 · Move a deal · U028 · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [API 03 · Client acquisition](../api/OP03.md) / transitionDeal

- Manual · Move a card or use the keyboard stage selector. Confirm required fields, owner, value and next action.
- Agentic · Ask to move a deal to negotiation. Supply missing evidence one field at a time.
- Check · A drag cannot bypass required steps. A changed version returns the current deal and diff.

CRM-16 · Lost, paused and reopened · U028 · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [API 03 · Client acquisition](../api/OP03.md) / transitionDeal

- Manual · Record reason, competitor if volunteered, revisit date and owner. Reopen without overwriting prior outcomes.
- Agentic · Ask which paused deals are due for review. Choose whether to reopen each.
- Check · Lost history stays in its original cohort. A paused opportunity cannot trigger a silent sales sequence.

CRM-17 · Products, pricing and discounts · U007 · [SP03 · Rates and contacts](../sprints/SP03.md) · [API 01 · Offline engagement](../api/OP01.md) / createRate

- Manual · Choose a service version, quantity, price book, approved discount and expiry.
- Agentic · Ask for the available package within the client budget. Review every rate and discount.
- Check · Out-of-policy discounts require authorized exception approval. Never change a sent quote in place.

CRM-18 · Proposal and negotiation · U013 · [SP05 · Quote and acceptance](../sprints/SP05.md) · [API 01 · Offline engagement](../api/OP01.md) / draftQuote

- Manual · Build a versioned quote, preview its client copy and record an authorized acceptance or counteroffer.
- Agentic · Ask for two quote alternatives and compare scope, dates, deposit and excluded work.
- Check · A draft does not imply delivery. A client's acceptance must refer to an exact current version.

CRM-19 · Win to delivery · U039 · [SP15 · Time, series and scope](../sprints/SP15.md) · [API 01 · Offline engagement](../api/OP01.md) / createProject

- Manual · Use accepted terms to create a project, milestone tasks, billing plan and named handover.
- Agentic · Ask to turn the accepted offer into a project. Review dependencies and deposit requirements.
- Check · Create a single project per conversion intent. A lost opportunity cannot silently become a contracted job.

## Inbox, tasks and calendar

CRM-20 · Unified conversations · U029 · [SP12 · First governed message](../sprints/SP12.md) · [API 02 · Assisted intake](../api/OP02.md) / createProposal

- Manual · Choose email, messaging, phone note or manual note. Confirm sender, recipient, thread and files.
- Agentic · Ask for a summary and draft a reply in the client's preferred language.
- Check · Provider coverage is conditional. When unavailable, prepare an export. Never infer delivery from a draft.

CRM-21 · Tasks and next action · U015 · [SP06 · Commitments and delivery](../sprints/SP06.md) · [API 01 · Offline engagement](../api/OP01.md) / createPromise

- Manual · Assign a call, meeting, todo, promised deliverable or reminder and set the due zone.
- Agentic · Ask what needs attention today. Review blocked work, reason and suggested next action.
- Check · An unowned task remains visible. Snoozing a reminder never changes an agreed deadline.

CRM-22 · Meetings and booking · U030 · [SP12 · First governed message](../sprints/SP12.md) · [API 01 · Offline engagement](../api/OP01.md) / holdSlot

- Manual · Offer slots with buffers, time zones and blackout dates. Review reschedule and cancellation requests.
- Agentic · Ask for mutually available times and preview the invitation.
- Check · Race two requests for the same slot. Only one becomes confirmed. External cancellation is routed to the owner if unsupported.

CRM-23 · Calls and handoff · U074 · [SP26 · Live call handoff](../sprints/SP26.md) · [API 08 · Calls and reception](../api/OP08.md) / saveRecap

- Manual · Record authorized notes, confirm critical fields and assign a follow-up task.
- Agentic · Ask for an intake recap, unresolved questions and a proposed callback.
- Check · No stored audio on refusal. Speaker identity alone grants no access. Live calls need separate evidence.

## Campaigns and workflow rules

CRM-24 · Audience segments · U034 · [SP13 · Retention and attribution](../sprints/SP13.md) · [API 03 · Client acquisition](../api/OP03.md) / previewSegment

- Manual · Build a dynamic segment and inspect inclusion, exclusion, purpose and sender brand.
- Agentic · Describe a cohort in everyday language. Review the equivalent filter and permitted audience.
- Check · Freeze a recipient snapshot for review. Newly matching people are excluded until a new decision.

CRM-25 · Follow-up sequences · U031 · [SP12 · First governed message](../sprints/SP12.md) · [API 03 · Client acquisition](../api/OP03.md) / planSequence

- Manual · Set steps, local hours, spacing, allowed channels, stop rules and maximum attempts.
- Agentic · Ask for a three-step follow-up for silent proposals. Review draft messages and timing.
- Check · A reply, opt-out, bounce, dispute or changed quote pauses the applicable steps. No blanket future approval.

CRM-26 · Campaigns and attribution · U034 · [SP13 · Retention and attribution](../sprints/SP13.md) · [API 03 · Client acquisition](../api/OP03.md) / draftCampaign

- Manual · Set campaign objective, source, intended audience, permitted variants, costs and reporting window.
- Agentic · Ask for a campaign draft and explain conversion denominators and missing data.
- Check · No bulk spam. Separate planned reach from confirmed delivery and correlation from causal lift.

CRM-27 · Workflow automation rules · U041 · [SP16 · Client review and continuity](../sprints/SP16.md) · [API 04 · People and delivery](../api/OP04.md) / previewRule

- Manual · Choose trigger, conditions and allowed local actions. Dry-run examples, inspect impact and activate a revision.
- Agentic · Describe a rule such as “if a quote expires, remind me.” Review the generated rule and exceptions.
- Check · Limit recursion and repeated events. An external step always returns to a fresh human approval.

## Post-sale relationship

CRM-28 · Client portal · U040 · [SP16 · Client review and continuity](../sprints/SP16.md) · [API 04 · People and delivery](../api/OP04.md) / createReviewGrant

- Manual · Invite the designated reviewer, share a scoped artifact and record version-bound comments.
- Agentic · Ask which clients owe feedback and prepare a reminder for a selected version.
- Check · Expired or forwarded invitations cannot expose other clients or financial records.

CRM-29 · Tickets and response targets · U078 · [SP27 · Support and renewal](../sprints/SP27.md) · [API 06 · Distribution](../api/OP06.md) / createCase

- Manual · Collect complaints, link related cases, set severity, business hours, escalation and response due time.
- Agentic · Ask for similar open tickets, applicable policy and a proposed answer.
- Check · Keep a manual queue for misrouted cases. A complaint stops related promotions automatically.

CRM-30 · Remedies and feedback · U079 · [SP27 · Support and renewal](../sprints/SP27.md) · [API 09 · Additional professions](../api/OP09.md) / prepareRemedy

- Manual · Review rework, credits, replacement or refund options. Request feedback separately when eligible.
- Agentic · Ask for a remedy comparison with cost, rights and timeline implications.
- Check · No suggested remedy can issue money. Refusing feedback never restricts support.

CRM-31 · Renewals and customer success · U081 · [SP27 · Support and renewal](../sprints/SP27.md) · [API 04 · People and delivery](../api/OP04.md) / createSeries

- Manual · Track entitlement, unused allowance, renewal date, agreed notice window and change of terms.
- Agentic · Ask which contracts are near renewal and why a relationship might need attention.
- Check · Show source signals and allow override. No autonomous charge or unapproved price increase.

## Money and operations

CRM-32 · Collections and credit control · U018 · [SP07 · Offline closeout](../sprints/SP07.md) · [API 01 · Offline engagement](../api/OP01.md) / recordCollection

- Manual · Record an advance, inspect unpaid work and allocate a receipt to an invoice later.
- Agentic · Ask which balances are due and draft a polite reminder with evidence.
- Check · One receipt stays one collection even after allocation. Suppress reminders on dispute or unknown balance.

CRM-33 · Refunds and disputes · U062 · [SP22 · Refunds and disputes](../sprints/SP22.md) · [API 07 · Financial operations](../api/OP07.md) / getRefundCapacity

- Manual · Inspect the original payment, pending holds, reason and capacity. Reconfirm before authorizing.
- Agentic · Ask what remains refundable and prepare a proposal with supporting references.
- Check · Only the authorized owner can confirm. A lost acknowledgement reserves capacity until reconciled.

CRM-34 · Customer orders and returns · U082 · [SP28 · Shop operations](../sprints/SP28.md) · [API 09 · Additional professions](../api/OP09.md) / reserveStock

- Manual · Track reserved, shipped, returned and inspected quantities in the customer timeline.
- Agentic · Ask about a partial delivery and propose alternatives based on actual available stock.
- Check · An inspected return and a money refund are independent events. No silent stock or payment changes.

## Management and portability

CRM-35 · Forecasts and dashboards · U091 · [SP30 · Operational cost and reporting](../sprints/SP30.md) · [API 02 · Assisted intake](../api/OP02.md) / getReport

- Manual · Select owner, period, pipeline and currency. Inspect weighted estimates, aging, wins, sources and workload.
- Agentic · Ask why forecast changed and drill through to contributing stage events.
- Check · Keep forecast, contracted revenue, invoiced amount and collected cash separate. Never sum currencies implicitly.

CRM-36 · Access and handover · U035 · [SP14 · Scoped teams and hosting](../sprints/SP14.md) · [API 04 · People and delivery](../api/OP04.md) / createInvite

- Manual · Set roles, ownership, assignment, private-note visibility and temporary cover.
- Agentic · Ask what needs reassignment before someone leaves. Review the handover list.
- Check · A delegate cannot inherit the old owner's approvals. Recheck scheduled work after revocation.

CRM-37 · Integrations and sync · U090 · [SP30 · Operational cost and reporting](../sprints/SP30.md) · [API 06 · Distribution](../api/OP06.md) / inspectConnection

- Manual · Inspect scopes and last sync, resolve conflicts, pause a connector or export the unresolved items.
- Agentic · Ask why a message or event is missing and review the evidence before reconciliation.
- Check · Never retry a possibly completed effect blindly. Verify disconnection before showing success.

CRM-38 · Privacy and exit · U093 · [SP31 · Incidents and disaster recovery](../sprints/SP31.md) · [API 01 · Offline engagement](../api/OP01.md) / exportManifest

- Manual · Review subject-level records, redact exports, restrict processing and prepare a handoff archive.
- Agentic · Ask which systems have a client's data. Review the inventory before sharing any export.
- Check · Owner verification, retention and legal holds apply. Block unsupported collection. No provider deletion action.

## Companion files
[Manual and Agentic comparison](../CRM.md) · [CRM matrix](features.csv)

## Referenced from
[Customer management from inquiry to renewal](DESIGN.md) · [CRM design evidence and limitations](SOURCES.md) · [Modules and features](../MODULES.md) · [Sprint 00 · decision record](../sprints/D0.md) · [SwytchFlow](../../README.md) · [Current state](../STATE.md) · [Product requirements document](../PRD.md) · [Sprint-wise development plan](../SPRINTS.md) · [SP01 · Local workspace](../sprints/SP01.md) · [SP02 · Import and recovery](../sprints/SP02.md) · [SP03 · Rates and contacts](../sprints/SP03.md) · [SP04 · Enquiry and availability](../sprints/SP04.md) · [SP05 · Quote and acceptance](../sprints/SP05.md) · [SP06 · Commitments and delivery](../sprints/SP06.md) · [SP07 · Offline closeout](../sprints/SP07.md) · [SP11 · Permitted lead sourcing](../sprints/SP11.md) · [SP12 · First governed message](../sprints/SP12.md) · [SP13 · Retention and attribution](../sprints/SP13.md) · [SP14 · Scoped teams and hosting](../sprints/SP14.md) · [SP15 · Time, series and scope](../sprints/SP15.md) · [SP16 · Client review and continuity](../sprints/SP16.md) · [SP22 · Refunds and disputes](../sprints/SP22.md) · [SP26 · Live call handoff](../sprints/SP26.md) · [SP27 · Support and renewal](../sprints/SP27.md) · [SP28 · Shop operations](../sprints/SP28.md) · [SP30 · Operational cost and reporting](../sprints/SP30.md) · [SP31 · Incidents and disaster recovery](../sprints/SP31.md) · [Acquisition and customer relationships](../CRM.md) · [High-level design](../architecture/HLD.md) · [Low-level design](../architecture/LLD.md) · [Database schema guide](../database/README.md)
