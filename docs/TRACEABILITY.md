# Case to API and research index

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](./STATE.md). [Guide](./START.md) · [Plan](./PLAN.md)

Use case → primary domain → proposed operations → provisional research questions. No mapped question means no direct link has been assigned. A link is not a validation result. See [Research mapping and appraisal protocol](research/README.md) and [Contract readiness and unresolved surfaces](api/GAPS.md).

## U001 · Solo setup

- [Screen and interaction specification](ux/SPEC.md) · [00 · Portable workspace](phases/P00.md)

- setupWorkspace [API 00 · Portable workspace](api/OP00.md)

- [R37 · Adoption](research/R37.md)

## U002 · Professional identity

- [Screen and interaction specification](ux/SPEC.md) · [00 · Portable workspace](phases/P00.md)

- setupWorkspace [API 00 · Portable workspace](api/OP00.md)

- No direct research question mapped.

## U003 · Starter recipes

- [User flows](UX-FLOWS.md) · [00 · Portable workspace](phases/P00.md)

- setupWorkspace [API 00 · Portable workspace](api/OP00.md) · proposeLayout [API 00 · Portable workspace](api/OP00.md)

- No direct research question mapped.

## U004 · Data portability

- [Data dictionary and persistence](DATA-MODEL.md) · [00 · Portable workspace](phases/P00.md)

- stageImport [API 00 · Portable workspace](api/OP00.md) · commitImport [API 00 · Portable workspace](api/OP00.md) · stageSource [API 00 · Portable workspace](api/OP00.md)

- No direct research question mapped.

## U005 · Consent and privacy

- [Data and communication lifecycle](PRIVACY.md) · [00 · Portable workspace](phases/P00.md)

- recordConsent [API 00 · Portable workspace](api/OP00.md) · withdrawConsent [API 00 · Portable workspace](api/OP00.md)

- [R28 · Privacy](research/R28.md) · [R39 · Choice design](research/R39.md)

## U006 · Workspace recovery

- [Reliability, incidents and business exit](RECOVERY.md) · [00 · Portable workspace](phases/P00.md)

- createBackup [API 00 · Portable workspace](api/OP00.md) · inspectRestore [API 00 · Portable workspace](api/OP00.md)

- No direct research question mapped.

## U007 · Service catalogue

- [Acquisition and customer relationships](CRM.md) · [01 · Offline engagement](phases/P01.md)

- createRate [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U008 · Price list intake

- [Evidence and memory](MEMORY.md) · [01 · Offline engagement](phases/P01.md)

- createRate [API 01 · Offline engagement](api/OP01.md) · confirmFacts [API 01 · Offline engagement](api/OP01.md) · stageSource [API 00 · Portable workspace](api/OP00.md) · previewFacts [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U009 · Contact book

- [Acquisition and customer relationships](CRM.md) · [01 · Offline engagement](phases/P01.md)

- createParty [API 01 · Offline engagement](api/OP01.md) · registerContact [API 01 · Offline engagement](api/OP01.md) · previewBatch [API 01 · Offline engagement](api/OP01.md) · getTimeline [API 01 · Offline engagement](api/OP01.md) · linkAlias [API 01 · Offline engagement](api/OP01.md)

- [R24 · Record linkage](research/R24.md)

## U010 · Enquiry

- [Acquisition and customer relationships](CRM.md) · [01 · Offline engagement](phases/P01.md)

- createOpportunity [API 01 · Offline engagement](api/OP01.md) · stageSource [API 00 · Portable workspace](api/OP00.md)

- No direct research question mapped.

## U011 · Discovery

- [Acquisition and customer relationships](CRM.md) · [01 · Offline engagement](phases/P01.md)

- createProject [API 01 · Offline engagement](api/OP01.md) · getProject [API 01 · Offline engagement](api/OP01.md) · stageSource [API 00 · Portable workspace](api/OP00.md) · qualifyLead [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U012 · Capacity

- [Algorithms and scale decisions](ALGORITHMS.md) · [01 · Offline engagement](phases/P01.md)

- holdSlot [API 01 · Offline engagement](api/OP01.md)

- [R22 · Scheduling](research/R22.md)

## U013 · Quote

- [Transition catalogue](WORKFLOW.md) · [01 · Offline engagement](phases/P01.md)

- draftQuote [API 01 · Offline engagement](api/OP01.md) · issueQuote [API 01 · Offline engagement](api/OP01.md) · readVersion [API 01 · Offline engagement](api/OP01.md) · getQuote [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U014 · Contracts

- [Transition catalogue](WORKFLOW.md) · [01 · Offline engagement](phases/P01.md)

- recordAcceptance [API 01 · Offline engagement](api/OP01.md) · issueQuote [API 01 · Offline engagement](api/OP01.md) · readVersion [API 01 · Offline engagement](api/OP01.md) · getQuote [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U015 · Commitments

- [Service delivery, renewals and support](SERVICE.md) · [01 · Offline engagement](phases/P01.md)

- getProject [API 01 · Offline engagement](api/OP01.md) · createPromise [API 01 · Offline engagement](api/OP01.md) · listProjects [API 01 · Offline engagement](api/OP01.md)

- [R10 · Planning](research/R10.md) · [R18 · Process models](research/R18.md)

## U016 · Milestones

- [Service delivery, renewals and support](SERVICE.md) · [01 · Offline engagement](phases/P01.md)

- createPromise [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U017 · Delivery

- [Files and object storage](OBJECT-STORAGE.md) · [01 · Offline engagement](phases/P01.md)

- exportManifest [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U018 · Manual collection

- [Money, documents and reconciliation](FINANCE.md) · [01 · Offline engagement](phases/P01.md)

- recordCollection [API 01 · Offline engagement](api/OP01.md) · stageSource [API 00 · Portable workspace](api/OP00.md) · getBalance [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U019 · Closeout

- [Service delivery, renewals and support](SERVICE.md) · [01 · Offline engagement](phases/P01.md)

- getProject [API 01 · Offline engagement](api/OP01.md) · closeProject [API 01 · Offline engagement](api/OP01.md) · getBalance [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U020 · Bilingual intake

- [Evidence and memory](MEMORY.md) · [02 · Assisted intake](phases/P02.md)

- extractFacts [API 02 · Assisted intake](api/OP02.md) · answerQuestion [API 02 · Assisted intake](api/OP02.md) · stageSource [API 00 · Portable workspace](api/OP00.md)

- [R26 · Numeracy](research/R26.md)

## U021 · Photo to facts

- [Evidence and memory](MEMORY.md) · [02 · Assisted intake](phases/P02.md)

- extractFacts [API 02 · Assisted intake](api/OP02.md) · getJob [API 02 · Assisted intake](api/OP02.md) · stageSource [API 00 · Portable workspace](api/OP00.md)

- [R13 · Invoice extraction](research/R13.md)

## U022 · Brief assistant

- [Agent conformance suite](AGENTS-CONFORMANCE.md) · [02 · Assisted intake](phases/P02.md)

- extractFacts [API 02 · Assisted intake](api/OP02.md) · createProposal [API 02 · Assisted intake](api/OP02.md)

- [R08 · Agent reliability](research/R08.md) · [R09 · Prompt injection](research/R09.md) · [R33 · Safety evaluation](research/R33.md)

## U023 · Memory corrections

- [Evidence and memory](MEMORY.md) · [02 · Assisted intake](phases/P02.md)

- confirmFacts [API 01 · Offline engagement](api/OP01.md) · readVersion [API 01 · Offline engagement](api/OP01.md) · stageSource [API 00 · Portable workspace](api/OP00.md) · previewFacts [API 01 · Offline engagement](api/OP01.md)

- [R12 · Memory](research/R12.md) · [R23 · Vector search](research/R23.md)

## U024 · Proposal writing

- [Intro and language guidance](../assets/brand/copy/README-intro.md) · [02 · Assisted intake](phases/P02.md)

- createProposal [API 02 · Assisted intake](api/OP02.md)

- [R11 · Grounding](research/R11.md) · [R14 · Writing](research/R14.md) · [R34 · Scoring](research/R34.md)

## U025 · Daily planning

- [User flows](UX-FLOWS.md) · [02 · Assisted intake](phases/P02.md)

- listEvents [API 02 · Assisted intake](api/OP02.md) · getReport [API 02 · Assisted intake](api/OP02.md) · listProjects [API 01 · Offline engagement](api/OP01.md)

- [R02 · Interruptions](research/R02.md)

## U026 · Manual equivalence

- [Agent conformance suite](AGENTS-CONFORMANCE.md) · [02 · Assisted intake](phases/P02.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · getProposal [API 02 · Assisted intake](api/OP02.md) · answerQuestion [API 02 · Assisted intake](api/OP02.md) · decideProposal [API 02 · Assisted intake](api/OP02.md) · readVersion [API 01 · Offline engagement](api/OP01.md)

- [R00 · Trust](research/R00.md) · [R01 · Mental models](research/R01.md)

## U027 · Client sourcing

- [Acquisition and customer relationships](CRM.md) · [03 · Client acquisition](phases/P03.md)

- createOpportunity [API 01 · Offline engagement](api/OP01.md) · exportManifest [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U028 · Lead pipeline

- [Acquisition and customer relationships](CRM.md) · [03 · Client acquisition](phases/P03.md)

- createOpportunity [API 01 · Offline engagement](api/OP01.md) · assignLead [API 03 · Client acquisition](api/OP03.md) · convertLead [API 03 · Client acquisition](api/OP03.md) · publishPipeline [API 03 · Client acquisition](api/OP03.md) · transitionDeal [API 03 · Client acquisition](api/OP03.md) · readDeal [API 03 · Client acquisition](api/OP03.md)

- [R17 · Ranking](research/R17.md)

## U029 · Messaging

- [Acquisition and customer relationships](CRM.md) · [03 · Client acquisition](phases/P03.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · getProposal [API 02 · Assisted intake](api/OP02.md) · decideProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U030 · Scheduling

- [Algorithms and scale decisions](ALGORITHMS.md) · [03 · Client acquisition](phases/P03.md)

- holdSlot [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U031 · Follow-up

- [Acquisition and customer relationships](CRM.md) · [03 · Client acquisition](phases/P03.md)

- withdrawConsent [API 00 · Portable workspace](api/OP00.md) · createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · planSequence [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U032 · Delivery receipts

- [Reliability, incidents and business exit](RECOVERY.md) · [03 · Client acquisition](phases/P03.md)

- enqueueAction [API 03 · Client acquisition](api/OP03.md) · getJob [API 02 · Assisted intake](api/OP02.md) · controlJob [API 03 · Client acquisition](api/OP03.md) · reconcileAction [API 03 · Client acquisition](api/OP03.md) · getOperation [API 03 · Client acquisition](api/OP03.md)

- [R19 · Recovery](research/R19.md)

## U033 · Retention

- [Acquisition and customer relationships](CRM.md) · [03 · Client acquisition](phases/P03.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U034 · Campaign measurement

- [Measurement dictionary](METRICS.md) · [03 · Client acquisition](phases/P03.md)

- getReport [API 02 · Assisted intake](api/OP02.md) · previewSegment [API 03 · Client acquisition](api/OP03.md) · draftCampaign [API 03 · Client acquisition](api/OP03.md)

- [R16 · Acquisition](research/R16.md)

## U035 · Team membership

- [Access matrix](PERMISSIONS.md) · [04 · People and delivery](phases/P04.md)

- createInvite [API 04 · People and delivery](api/OP04.md) · revokeMembership [API 04 · People and delivery](api/OP04.md)

- [R27 · Authorization](research/R27.md)

## U036 · Subcontracting

- [Access matrix](PERMISSIONS.md) · [04 · People and delivery](phases/P04.md)

- createInvite [API 04 · People and delivery](api/OP04.md)

- [R35 · Delegation](research/R35.md)

## U037 · Time and expenses

- [Service delivery, renewals and support](SERVICE.md) · [04 · People and delivery](phases/P04.md)

- logTime [API 04 · People and delivery](api/OP04.md)

- [R03 · Freelance labour](research/R03.md) · [R38 · Worker control](research/R38.md)

## U038 · Recurring work

- [Service delivery, renewals and support](SERVICE.md) · [04 · People and delivery](phases/P04.md)

- createSeries [API 04 · People and delivery](api/OP04.md)

- No direct research question mapped.

## U039 · Scope change

- [Paper rehearsal for a paid project](WALKTHROUGH.md) · [04 · People and delivery](phases/P04.md)

- draftChange [API 04 · People and delivery](api/OP04.md) · approveChange [API 04 · People and delivery](api/OP04.md) · readVersion [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U040 · Client portal

- [Client review and team handoff](PORTAL.md) · [04 · People and delivery](phases/P04.md)

- createInvite [API 04 · People and delivery](api/OP04.md) · reviewVersion [API 04 · People and delivery](api/OP04.md) · createReviewGrant [API 04 · People and delivery](api/OP04.md)

- [R29 · Access](research/R29.md)

## U041 · Notifications

- [User flows](UX-FLOWS.md) · [04 · People and delivery](phases/P04.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · listEvents [API 02 · Assisted intake](api/OP02.md) · previewRule [API 04 · People and delivery](api/OP04.md)

- No direct research question mapped.

## U042 · Multi-device conflict

- [Optional hosting and deployment](DEPLOY-VM.md) · [04 · People and delivery](phases/P04.md)

- mergeDraft [API 04 · People and delivery](api/OP04.md)

- [R21 · Offline work](research/R21.md)

## U043 · Availability

- [Service delivery, renewals and support](SERVICE.md) · [04 · People and delivery](phases/P04.md)

- holdSlot [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U044 · Media intake

- [Files and object storage](OBJECT-STORAGE.md) · [05 · Creative production](phases/P05.md)

- registerAsset [API 05 · Creative production](api/OP05.md)

- No direct research question mapped.

## U045 · Research and script

- [Creative production and rights](MEDIA.md) · [05 · Creative production](phases/P05.md)

- saveArtifact [API 05 · Creative production](api/OP05.md)

- [R04 · Creator work](research/R04.md)

## U046 · Editing

- [Creative production and rights](MEDIA.md) · [05 · Creative production](phases/P05.md)

- saveArtifact [API 05 · Creative production](api/OP05.md)

- [R15 · Video](research/R15.md)

## U047 · Design variants

- [Creative production and rights](MEDIA.md) · [05 · Creative production](phases/P05.md)

- saveArtifact [API 05 · Creative production](api/OP05.md)

- No direct research question mapped.

## U048 · Version review

- [Client review and team handoff](PORTAL.md) · [05 · Creative production](phases/P05.md)

- reviewVersion [API 04 · People and delivery](api/OP04.md) · readVersion [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U049 · Export queue

- [Files and object storage](OBJECT-STORAGE.md) · [05 · Creative production](phases/P05.md)

- getJob [API 02 · Assisted intake](api/OP02.md) · controlJob [API 03 · Client acquisition](api/OP03.md) · renderArtifact [API 05 · Creative production](api/OP05.md)

- [R36 · Rust concurrency](research/R36.md)

## U050 · Usage rights

- [Creative production and rights](MEDIA.md) · [05 · Creative production](phases/P05.md)

- registerAsset [API 05 · Creative production](api/OP05.md)

- No direct research question mapped.

## U051 · Client delivery

- [Creative production and rights](MEDIA.md) · [05 · Creative production](phases/P05.md)

- exportManifest [API 01 · Offline engagement](api/OP01.md) · createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U052 · Channel setup

- [Swytchcode authorization investigation](SWYTCHCODE-OAUTH-REPORT.md) · [06 · Distribution](phases/P06.md)

- inspectConnection [API 06 · Distribution](api/OP06.md)

- No direct research question mapped.

## U053 · Distribution

- [Channel distribution and community](PUBLISHING.md) · [06 · Distribution](phases/P06.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · decideProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · getJob [API 02 · Assisted intake](api/OP02.md) · reconcileAction [API 03 · Client acquisition](api/OP03.md) · getOperation [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U054 · Calendar

- [Channel distribution and community](PUBLISHING.md) · [06 · Distribution](phases/P06.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · listEvents [API 02 · Assisted intake](api/OP02.md)

- No direct research question mapped.

## U055 · Community

- [Service delivery, renewals and support](SERVICE.md) · [06 · Distribution](phases/P06.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · createCase [API 06 · Distribution](api/OP06.md)

- No direct research question mapped.

## U056 · Analytics

- [Measurement dictionary](METRICS.md) · [06 · Distribution](phases/P06.md)

- getReport [API 02 · Assisted intake](api/OP02.md)

- No direct research question mapped.

## U057 · Repurposing

- [Channel distribution and community](PUBLISHING.md) · [06 · Distribution](phases/P06.md)

- saveArtifact [API 05 · Creative production](api/OP05.md)

- No direct research question mapped.

## U058 · Invoice issue

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- draftInvoice [API 07 · Financial operations](api/OP07.md) · issueInvoice [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U059 · Payment links

- [Provider capability register](CONNECTORS.md) · [07 · Financial operations](phases/P07.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U060 · Payment reconciliation

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- reconcileAction [API 03 · Client acquisition](api/OP03.md) · allocatePayment [API 07 · Financial operations](api/OP07.md) · getBalance [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U061 · Local and cash

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- recordCollection [API 01 · Offline engagement](api/OP01.md) · getBalance [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U062 · Refund

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · decideProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · reconcileAction [API 03 · Client acquisition](api/OP03.md) · getOperation [API 03 · Client acquisition](api/OP03.md) · readVersion [API 01 · Offline engagement](api/OP01.md) · getRefundCapacity [API 07 · Financial operations](api/OP07.md)

- [R20 · Concurrency](research/R20.md)

## U063 · Dispute

- [Service delivery, renewals and support](SERVICE.md) · [07 · Financial operations](phases/P07.md)

- openDispute [API 07 · Financial operations](api/OP07.md) · getRefundCapacity [API 07 · Financial operations](api/OP07.md)

- [R25 · Payment anomalies](research/R25.md)

## U064 · Credit notes

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- creditInvoice [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U065 · Dunning

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md)

- No direct research question mapped.

## U066 · Expenses

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- recordExpense [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U067 · Suppliers

- [Orders, supplier work and returns](COMMERCE.md) · [07 · Financial operations](phases/P07.md)

- createPurchase [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U068 · Reconciliation close

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- closePeriod [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U069 · Cash forecast

- [Measurement dictionary](METRICS.md) · [07 · Financial operations](phases/P07.md)

- getReport [API 02 · Assisted intake](api/OP02.md)

- No direct research question mapped.

## U070 · Cross-currency

- [Money, documents and reconciliation](FINANCE.md) · [07 · Financial operations](phases/P07.md)

- draftInvoice [API 07 · Financial operations](api/OP07.md) · allocatePayment [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U071 · Accountant handoff

- [Data and communication lifecycle](PRIVACY.md) · [07 · Financial operations](phases/P07.md)

- exportManifest [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U072 · Voice notes

- [Voice intake and reception](VOICE.md) · [08 · Calls and reception](phases/P08.md)

- extractFacts [API 02 · Assisted intake](api/OP02.md)

- [R05 · Indic speech](research/R05.md) · [R31 · Local inference](research/R31.md)

## U073 · Reception

- [Voice intake and reception](VOICE.md) · [08 · Calls and reception](phases/P08.md)

- startIntake [API 08 · Calls and reception](api/OP08.md)

- [R07 · Spoken identity](research/R07.md)

## U074 · Live interaction

- [Voice intake and reception](VOICE.md) · [08 · Calls and reception](phases/P08.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · startIntake [API 08 · Calls and reception](api/OP08.md)

- [R06 · Conversation timing](research/R06.md)

## U075 · Caller verification

- [Access matrix](PERMISSIONS.md) · [08 · Calls and reception](phases/P08.md)

- startIntake [API 08 · Calls and reception](api/OP08.md)

- No direct research question mapped.

## U076 · Missed appointment

- [Voice intake and reception](VOICE.md) · [08 · Calls and reception](phases/P08.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · saveRecap [API 08 · Calls and reception](api/OP08.md)

- No direct research question mapped.

## U077 · Call summary

- [Voice intake and reception](VOICE.md) · [08 · Calls and reception](phases/P08.md)

- saveRecap [API 08 · Calls and reception](api/OP08.md)

- No direct research question mapped.

## U078 · Support desk

- [Service delivery, renewals and support](SERVICE.md) · [09 · Additional professions](phases/P09.md)

- createCase [API 06 · Distribution](api/OP06.md)

- No direct research question mapped.

## U079 · Service recovery

- [Service delivery, renewals and support](SERVICE.md) · [09 · Additional professions](phases/P09.md)

- createProposal [API 02 · Assisted intake](api/OP02.md) · enqueueAction [API 03 · Client acquisition](api/OP03.md) · createCase [API 06 · Distribution](api/OP06.md) · prepareRemedy [API 09 · Additional professions](api/OP09.md)

- No direct research question mapped.

## U080 · Knowledge base

- [Evidence and memory](MEMORY.md) · [09 · Additional professions](phases/P09.md)

- createCase [API 06 · Distribution](api/OP06.md)

- No direct research question mapped.

## U081 · Retainers

- [Service delivery, renewals and support](SERVICE.md) · [09 · Additional professions](phases/P09.md)

- createSeries [API 04 · People and delivery](api/OP04.md)

- No direct research question mapped.

## U082 · Shop orders

- [Orders, supplier work and returns](COMMERCE.md) · [09 · Additional professions](phases/P09.md)

- reserveStock [API 09 · Additional professions](api/OP09.md)

- No direct research question mapped.

## U083 · Fulfilment

- [Orders, supplier work and returns](COMMERCE.md) · [09 · Additional professions](phases/P09.md)

- fulfilOrder [API 09 · Additional professions](api/OP09.md)

- No direct research question mapped.

## U084 · Returns

- [Orders, supplier work and returns](COMMERCE.md) · [09 · Additional professions](phases/P09.md)

- receiveReturn [API 09 · Additional professions](api/OP09.md)

- No direct research question mapped.

## U085 · Procurement

- [Orders, supplier work and returns](COMMERCE.md) · [09 · Additional professions](phases/P09.md)

- createPurchase [API 07 · Financial operations](api/OP07.md)

- No direct research question mapped.

## U086 · Consulting

- [Service delivery, renewals and support](SERVICE.md) · [09 · Additional professions](phases/P09.md)

- createProject [API 01 · Offline engagement](api/OP01.md) · logTime [API 04 · People and delivery](api/OP04.md)

- No direct research question mapped.

## U087 · Sponsored creator

- [Creative production and rights](MEDIA.md) · [09 · Additional professions](phases/P09.md)

- createProject [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U088 · Agency coordination

- [Access matrix](PERMISSIONS.md) · [09 · Additional professions](phases/P09.md)

- createProject [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U089 · Cost guard

- [Cost and quota control](COSTS.md) · [10 · Operations and exit](phases/P10.md)

- getBudget [API 10 · Operations and exit](api/OP10.md)

- [R32 · Routing cost](research/R32.md)

## U090 · Connection health

- [Provider capability register](CONNECTORS.md) · [10 · Operations and exit](phases/P10.md)

- inspectConnection [API 06 · Distribution](api/OP06.md)

- No direct research question mapped.

## U091 · Business reporting

- [Measurement dictionary](METRICS.md) · [10 · Operations and exit](phases/P10.md)

- getReport [API 02 · Assisted intake](api/OP02.md)

- No direct research question mapped.

## U092 · Incident response

- [Reliability, incidents and business exit](RECOVERY.md) · [10 · Operations and exit](phases/P10.md)

- controlJob [API 03 · Client acquisition](api/OP03.md) · suspendDispatch [API 10 · Operations and exit](api/OP10.md)

- [R30 · Failure testing](research/R30.md)

## U093 · Privacy requests

- [Data and communication lifecycle](PRIVACY.md) · [10 · Operations and exit](phases/P10.md)

- withdrawConsent [API 00 · Portable workspace](api/OP00.md) · exportManifest [API 01 · Offline engagement](api/OP01.md)

- No direct research question mapped.

## U094 · Disaster recovery

- [Reliability, incidents and business exit](RECOVERY.md) · [10 · Operations and exit](phases/P10.md)

- createBackup [API 00 · Portable workspace](api/OP00.md) · inspectRestore [API 00 · Portable workspace](api/OP00.md)

- No direct research question mapped.

## U095 · Staff exit

- [Access matrix](PERMISSIONS.md) · [10 · Operations and exit](phases/P10.md)

- revokeMembership [API 04 · People and delivery](api/OP04.md)

- No direct research question mapped.

## U096 · Business closure

- [Reliability, incidents and business exit](RECOVERY.md) · [10 · Operations and exit](phases/P10.md)

- exportManifest [API 01 · Offline engagement](api/OP01.md) · prepareClosure [API 10 · Operations and exit](api/OP10.md)

- No direct research question mapped.

## U097 · Open-source release

- [Release and rollback](RELEASE.md) · [10 · Operations and exit](phases/P10.md)

- Release rehearsal. No application route.

- No direct research question mapped.

## Interpreting absence
Thirty distinct use cases have proposed topic mappings. The remaining 67 require new evidence or a documented rationale for relying on workflow or standards requirements. Release rehearsal U097 is an operational proof rather than an application endpoint.

## Delivery references
[Primary sprint for every case](sprints/BACKLOG.md) · [Functional requirements and release slices](REQUIREMENTS.md)

## Sprint 00 review
[Sprint 00 · decision record](sprints/D0.md) · [Gap dispositions · 11 product and 8 contract items](sprints/D0-GAPS.md) · [Four critical traces and contract corrections](sprints/CONTRACT-REVIEW.md) · [Research review · what changed and what remains](research/D0-REVIEW.md)

## Companion files
[Use-case links](traceability.csv)

## Referenced from
