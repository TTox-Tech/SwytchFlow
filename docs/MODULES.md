# Modules and features

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

Customer management · [Customer management from inquiry to renewal](crm/DESIGN.md) · [CRM workflows by mode](crm/WORKFLOWS.md) · [SwytchDrive reference and adaptation](crm/REFERENCE.md) · [Ten product name candidates](crm/NAMES.md)

This view groups the original cases by the task an owner wants to complete. Module IDs are navigation labels, not a new build order. Every capability is proposed. [Sprint 00 · planning review only](sprints/SP00.md) is still the active gate.

## M01 · Workspace and business identity

Set up brands, languages and working hours, try sample projects and import existing work.

- Local · Work without an account. Preview changes before importing a CSV.

- Approval or limit · Require confirmation for ambiguous imports. Isolate sample data from live reporting.

- Journey · A designer switches between personal and agency work without mixing contact lists.

- Features · U001 [00 · Portable workspace](phases/P00.md) Solo setup · U002 [00 · Portable workspace](phases/P00.md) Professional identity · U003 [00 · Portable workspace](phases/P00.md) Starter recipes · U004 [00 · Portable workspace](phases/P00.md) Data portability

- Sprints · [SP01 · Local workspace](sprints/SP01.md) · [SP02 · Import and recovery](sprints/SP02.md)

## M02 · Contacts and discovery

Record enquiries, decision-makers, requirements, budget, exclusions and missing details.

- Local · Paste a brief and link it to a person and business locally.

- Approval or limit · Shared phone numbers require a person to resolve the client. A referral grants no sending permission.

- Journey · The buyer, creative reviewer and invoice recipient belong to one company but hold different roles.

- Features · U009 [01 · Offline engagement](phases/P01.md) Contact book · U010 [01 · Offline engagement](phases/P01.md) Enquiry · U011 [01 · Offline engagement](phases/P01.md) Discovery

- Sprints · [SP03 · Rates and contacts](sprints/SP03.md) · [SP04 · Enquiry and availability](sprints/SP04.md)

## M03 · Lead generation and retention

Assemble a rights-cleared portfolio, track referrals and opportunities, follow up and measure conversion.

- Local · Track leads, reasons for loss and channel cohorts manually.

- Approval or limit · Permission and rights checks before outreach. No scraping, automatic cold campaigns or guaranteed client acquisition.

- Journey · After a referral becomes paid work, request a testimonial only if allowed and no complaint is open.

- Features · U027 [03 · Client acquisition](phases/P03.md) Client sourcing · U028 [03 · Client acquisition](phases/P03.md) Lead pipeline · U033 [03 · Client acquisition](phases/P03.md) Retention · U034 [03 · Client acquisition](phases/P03.md) Campaign measurement

- Sprints · [SP11 · Permitted lead sourcing](sprints/SP11.md) · [SP13 · Retention and attribution](sprints/SP13.md)

## M04 · Catalogue, quotes and agreements

Maintain service rates, quote packages, freeze terms, record acceptance and price scope changes.

- Local · Build printable estimates and attach manual acceptance evidence.

- Approval or limit · Review recipients and changed terms. No legal validity or e-signature service is assumed.

- Journey · Three reels become four. Show the ₹3,000 difference before the client accepts it.

- Features · U007 [01 · Offline engagement](phases/P01.md) Service catalogue · U008 [01 · Offline engagement](phases/P01.md) Price list intake · U013 [01 · Offline engagement](phases/P01.md) Quote · U014 [01 · Offline engagement](phases/P01.md) Contracts · U039 [04 · People and delivery](phases/P04.md) Scope change

- Sprints · [SP03 · Rates and contacts](sprints/SP03.md) · [SP05 · Quote and acceptance](sprints/SP05.md) · [SP15 · Time, series and scope](sprints/SP15.md)

## M05 · Inbox and communication

Prepare replies, handle reminders, inspect delivery evidence and escalate an unanswered assignment.

- Local · Draft messages and export text with exact attachments.

- Approval or limit · Live send requires an approved account, recipient, current consent and Swytchcode route. A lost acknowledgement pauses retries.

- Journey · The client replies while a balance reminder is queued. The stale message stops.

- Features · U029 [03 · Client acquisition](phases/P03.md) Messaging · U031 [03 · Client acquisition](phases/P03.md) Follow-up · U032 [03 · Client acquisition](phases/P03.md) Delivery receipts · U041 [04 · People and delivery](phases/P04.md) Notifications

- Sprints · [SP12 · First governed message](sprints/SP12.md) · [SP16 · Client review and continuity](sprints/SP16.md)

## M06 · Calendar and daily planning

Check capacity, hold time slots, set quiet hours, plan the day and arrange holiday cover.

- Local · Calculate availability and review the next action in local time.

- Approval or limit · External booking needs a supported connector. An offline device cannot promise remote scheduling.

- Journey · Two people request Friday at 6 pm. Only one can reserve the last slot.

- Features · U012 [01 · Offline engagement](phases/P01.md) Capacity · U025 [02 · Assisted intake](phases/P02.md) Daily planning · U030 [03 · Client acquisition](phases/P03.md) Scheduling · U043 [04 · People and delivery](phases/P04.md) Availability

- Sprints · [SP04 · Enquiry and availability](sprints/SP04.md) · [SP10 · Equivalent manual and agent flows](sprints/SP10.md) · [SP12 · First governed message](sprints/SP12.md) · [SP16 · Client review and continuity](sprints/SP16.md)

## M07 · Projects, promises and delivery

Track dependencies, deposits, milestones, revisions, recurring work, completion evidence and open balances.

- Local · Plan work and generate an artifact manifest locally.

- Approval or limit · A blocked milestone requires a reviewed exception. A local export never counts as delivered.

- Journey · Late footage shifts the forecast. The original deadline stays visible until renegotiated.

- Features · U015 [01 · Offline engagement](phases/P01.md) Commitments · U016 [01 · Offline engagement](phases/P01.md) Milestones · U017 [01 · Offline engagement](phases/P01.md) Delivery · U019 [01 · Offline engagement](phases/P01.md) Closeout · U038 [04 · People and delivery](phases/P04.md) Recurring work

- Sprints · [SP06 · Commitments and delivery](sprints/SP06.md) · [SP07 · Offline closeout](sprints/SP07.md) · [SP15 · Time, series and scope](sprints/SP15.md)

## M08 · Agent, documents and memory

Read Hindi, English and Hinglish briefs, propose facts from documents, draft proposals and correct remembered rates.

- Local · Use manual entry and templates. Local OCR or inference depends on an available approved runtime.

- Approval or limit · External processing requires permission and a verified route. The agent never authorizes a send or payment.

- Journey · “12k total, 3k abhi” produces separate amount candidates and a question about currency.

- Features · U020 [02 · Assisted intake](phases/P02.md) Bilingual intake · U021 [02 · Assisted intake](phases/P02.md) Photo to facts · U022 [02 · Assisted intake](phases/P02.md) Brief assistant · U023 [02 · Assisted intake](phases/P02.md) Memory corrections · U024 [02 · Assisted intake](phases/P02.md) Proposal writing · U026 [02 · Assisted intake](phases/P02.md) Manual equivalence

- Sprints · [SP08 · Bilingual evidence intake](sprints/SP08.md) · [SP09 · Source-backed proposals](sprints/SP09.md) · [SP10 · Equivalent manual and agent flows](sprints/SP10.md)

## M09 · Team and contractors

Assign jobs, record hours, handle offline draft conflicts and transfer work when someone leaves.

- Local · Record assignments and time locally. Shared access needs an authoritative service.

- Approval or limit · Limit grants by scope and expiry. A handover cannot transfer someone's approval.

- Journey · A subcontractor sees assigned footage without seeing client margins.

- Features · U035 [04 · People and delivery](phases/P04.md) Team membership · U036 [04 · People and delivery](phases/P04.md) Subcontracting · U037 [04 · People and delivery](phases/P04.md) Time and expenses · U042 [04 · People and delivery](phases/P04.md) Multi-device conflict · U095 [10 · Operations and exit](phases/P10.md) Staff exit

- Sprints · [SP14 · Scoped teams and hosting](sprints/SP14.md) · [SP15 · Time, series and scope](sprints/SP15.md) · [SP16 · Client review and continuity](sprints/SP16.md) · [SP32 · Exit and public release](sprints/SP32.md)

## M10 · Client portal and review

Share a specific version, collect timestamped feedback and hand over approved files.

- Local · Export a review package and record client evidence manually.

- Approval or limit · Remote review requires authenticated access. New bytes invalidate prior approval.

- Journey · A correction at 00:14 on V2 remains on V2 after V3 is uploaded.

- Features · U040 [04 · People and delivery](phases/P04.md) Client portal · U048 [05 · Creative production](phases/P05.md) Version review · U051 [05 · Creative production](phases/P05.md) Client delivery

- Sprints · [SP16 · Client review and continuity](sprints/SP16.md) · [SP18 · Review and final export](sprints/SP18.md)

## M11 · Creative studio

Inventory footage, research scripts, propose cuts, prepare subtitles and thumbnails, check rights and queue exports.

- Local · Use portable edit lists, scripts and manifests. Native rendering is conditional on reviewed codecs and resources.

- Approval or limit · Keep originals unchanged. Reject missing rights, inaccurate captions and incomplete exports before release.

- Journey · A 30-minute interview becomes three suggested cuts that the editor can refine in an existing editor.

- Features · U044 [05 · Creative production](phases/P05.md) Media intake · U045 [05 · Creative production](phases/P05.md) Research and script · U046 [05 · Creative production](phases/P05.md) Editing · U047 [05 · Creative production](phases/P05.md) Design variants · U049 [05 · Creative production](phases/P05.md) Export queue · U050 [05 · Creative production](phases/P05.md) Usage rights

- Sprints · [SP17 · Source to creative draft](sprints/SP17.md) · [SP18 · Review and final export](sprints/SP18.md)

## M12 · Publishing and audience

Adapt approved work per channel, schedule posts, inspect status, triage comments and compare performance.

- Local · Produce per-channel packages and a posting calendar.

- Approval or limit · Live posting requires an approved supported channel, visibility and publication evidence. Do not retry successful destinations.

- Journey · One video goes live, another is processing and a third fails. Each has its own status.

- Features · U052 [06 · Distribution](phases/P06.md) Channel setup · U053 [06 · Distribution](phases/P06.md) Distribution · U054 [06 · Distribution](phases/P06.md) Calendar · U055 [06 · Distribution](phases/P06.md) Community · U056 [06 · Distribution](phases/P06.md) Analytics · U057 [06 · Distribution](phases/P06.md) Repurposing

- Sprints · [SP19 · Destination control](sprints/SP19.md) · [SP20 · Community and repurposing](sprints/SP20.md)

## M13 · Invoices and collections

Record advances and cash, issue invoices, prepare hosted payment links, allocate receipts and follow up on balances.

- Local · Record a receipt against an accepted agreement before invoicing is available.

- Approval or limit · Formal issue needs a validated jurisdiction profile. Processor confirmation is distinct from an owner entry.

- Journey · A ₹6,000 advance recorded offline is later allocated once to an invoice.

- Features · U018 [01 · Offline engagement](phases/P01.md) Manual collection · U058 [07 · Financial operations](phases/P07.md) Invoice issue · U059 [07 · Financial operations](phases/P07.md) Payment links · U060 [07 · Financial operations](phases/P07.md) Payment reconciliation · U061 [07 · Financial operations](phases/P07.md) Local and cash · U065 [07 · Financial operations](phases/P07.md) Dunning

- Sprints · [SP07 · Offline closeout](sprints/SP07.md) · [SP21 · Invoices and collections](sprints/SP21.md) · [SP22 · Refunds and disputes](sprints/SP22.md)

## M14 · Refunds and disputes

Calculate refundable capacity, reserve partial refunds, pause disputes and issue linked credit notes.

- Local · Prepare remedy records and attach externally verified evidence.

- Approval or limit · Fresh owner approval, original instrument, no duplicate effect. Unknown outcomes stay reserved.

- Journey · Two simultaneous ₹2,000 requests compete for ₹3,000 remaining capacity. Only one can reserve.

- Features · U062 [07 · Financial operations](phases/P07.md) Refund · U063 [07 · Financial operations](phases/P07.md) Dispute · U064 [07 · Financial operations](phases/P07.md) Credit notes

- Sprints · [SP22 · Refunds and disputes](sprints/SP22.md)

## M15 · Expenses, cash flow and accounting

Split expenses, track supplier commitments, reconcile statements, forecast cash and prepare an accountant export.

- Local · Maintain records and compare statements with explicit cost assumptions.

- Approval or limit · Require review of exchange rates, period adjustments and fields shared with an accountant. No automatic tax filing or supplier payout.

- Journey · A ₹150 processing fee reduces merchant cash without increasing customer debt.

- Features · U066 [07 · Financial operations](phases/P07.md) Expenses · U067 [07 · Financial operations](phases/P07.md) Suppliers · U068 [07 · Financial operations](phases/P07.md) Reconciliation close · U069 [07 · Financial operations](phases/P07.md) Cash forecast · U070 [07 · Financial operations](phases/P07.md) Cross-currency · U071 [07 · Financial operations](phases/P07.md) Accountant handoff

- Sprints · [SP23 · Expenses and close](sprints/SP23.md) · [SP24 · Forecast and accountant handoff](sprints/SP24.md)

## M16 · Calls and reception

Review voice notes, handle inbound calls, confirm details, transfer to a person and prepare callback tasks.

- Local · Type notes or review locally processed clips where available.

- Approval or limit · Live calls require governed media, lawful setup, permission and handoff. Voice identity alone grants no financial access.

- Journey · A caller declines recording. Offer text or a human without storing audio.

- Features · U072 [08 · Calls and reception](phases/P08.md) Voice notes · U073 [08 · Calls and reception](phases/P08.md) Reception · U074 [08 · Calls and reception](phases/P08.md) Live interaction · U075 [08 · Calls and reception](phases/P08.md) Caller verification · U076 [08 · Calls and reception](phases/P08.md) Missed appointment · U077 [08 · Calls and reception](phases/P08.md) Call summary

- Sprints · [SP25 · Voice notes and reception](sprints/SP25.md) · [SP26 · Live call handoff](sprints/SP26.md)

## M17 · Support and retainers

Track complaints, service remedies, historical policies, renewal dates and unused allowance.

- Local · Handle cases and review renewal terms without a live channel.

- Approval or limit · A remedy or changed renewal needs its own authority. No automatic refund.

- Journey · One unused video rolls into April only once, even after replaying period close.

- Features · U078 [09 · Additional professions](phases/P09.md) Support desk · U079 [09 · Additional professions](phases/P09.md) Service recovery · U080 [09 · Additional professions](phases/P09.md) Knowledge base · U081 [09 · Additional professions](phases/P09.md) Retainers

- Sprints · [SP27 · Support and renewal](sprints/SP27.md)

## M18 · Shop, stock and purchasing

Reserve eligible stock, split shipments, manage returns, inspect damaged goods and review reorders.

- Local · Maintain movements and prepare proposed supplier orders.

- Approval or limit · Concurrent reservations require one writer. Physical return and payment refund are separate decisions.

- Journey · One returned unit enters quarantine and cannot be promised to the next buyer.

- Features · U082 [09 · Additional professions](phases/P09.md) Shop orders · U083 [09 · Additional professions](phases/P09.md) Fulfilment · U084 [09 · Additional professions](phases/P09.md) Returns · U085 [09 · Additional professions](phases/P09.md) Procurement

- Sprints · [SP28 · Shop operations](sprints/SP28.md)

## M19 · Profession templates

Use consulting sessions, sponsored content or agency coordination without mandatory irrelevant fields.

- Local · Adapt a clean local template to the active business.

- Approval or limit · Review confidentiality, sponsor embargo and brand scopes before sharing.

- Journey · A consultant completes a paid session without creating any media artifact.

- Features · U086 [09 · Additional professions](phases/P09.md) Consulting · U087 [09 · Additional professions](phases/P09.md) Sponsored creator · U088 [09 · Additional professions](phases/P09.md) Agency coordination

- Sprints · [SP29 · Cross-profession validation](sprints/SP29.md)

## M20 · Costs, connections and insights

See provider usage, spend limits, connection health, profitability and unmeasured costs.

- Local · Read historical usage and estimates without a network connection.

- Approval or limit · Unknown price cannot be treated as zero. Recheck provider entitlement before charging.

- Journey · The owner reaches a monthly quota. Paid steps pause while drafts remain accessible.

- Features · U089 [10 · Operations and exit](phases/P10.md) Cost guard · U090 [10 · Operations and exit](phases/P10.md) Connection health · U091 [10 · Operations and exit](phases/P10.md) Business reporting

- Sprints · [SP30 · Operational cost and reporting](sprints/SP30.md)

## M21 · Privacy, continuity and exit

Review permissions, restore backups, handle privacy requests, stop dispatch and export a business archive.

- Local · Restore an isolated profile and export readable records locally.

- Approval or limit · Unlock dispatch only after reconciliation. Unsupported data obligations block collection.

- Journey · A backup predates a refund. The owner verifies external status before work resumes.

- Features · U005 [00 · Portable workspace](phases/P00.md) Consent and privacy · U006 [00 · Portable workspace](phases/P00.md) Workspace recovery · U092 [10 · Operations and exit](phases/P10.md) Incident response · U093 [10 · Operations and exit](phases/P10.md) Privacy requests · U094 [10 · Operations and exit](phases/P10.md) Disaster recovery · U096 [10 · Operations and exit](phases/P10.md) Business closure · U097 [10 · Operations and exit](phases/P10.md) Open-source release

- Sprints · [SP02 · Import and recovery](sprints/SP02.md) · [SP31 · Incidents and disaster recovery](sprints/SP31.md) · [SP32 · Exit and public release](sprints/SP32.md)

## Companion files
[Manual and Agentic comparison](./CRM.md) · [CRM matrix](crm/features.csv) · [Browse the module cards](./MODULES.md) · [Feature matrix](modules.csv)

## Referenced from
