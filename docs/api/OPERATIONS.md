# Operation directory

> SwytchFlow · Design reference, edition 10. For implemented scope and later decisions see [current state](../STATE.md). [Guide](../START.md) · [Plan](../PLAN.md)

[API conventions and transport bindings](README.md) defines shared semantics. [Case to API and research index](../TRACEABILITY.md) indexes all participating cases.

- [API 00 · Portable workspace](OP00.md) · setupWorkspace, stageImport, commitImport, recordConsent, withdrawConsent, createBackup, inspectRestore, stageSource, proposeLayout
- [API 01 · Offline engagement](OP01.md) · createRate, createParty, createOpportunity, createProject, getProject, holdSlot, draftQuote, recordAcceptance, createPromise, exportManifest, recordCollection, closeProject, confirmFacts, issueQuote, listProjects, readVersion, registerContact, getQuote, getBalance, previewFacts, previewBatch, getTimeline, linkAlias, qualifyLead
- [API 02 · Assisted intake](OP02.md) · extractFacts, createProposal, getProposal, answerQuestion, decideProposal, getJob, listEvents, getReport
- [API 03 · Client acquisition](OP03.md) · enqueueAction, controlJob, reconcileAction, getOperation, assignLead, convertLead, publishPipeline, transitionDeal, previewSegment, planSequence, draftCampaign, readDeal
- [API 04 · People and delivery](OP04.md) · createInvite, revokeMembership, logTime, createSeries, draftChange, mergeDraft, reviewVersion, approveChange, previewRule, createReviewGrant
- [API 05 · Creative production](OP05.md) · registerAsset, saveArtifact, renderArtifact
- [API 06 · Distribution](OP06.md) · inspectConnection, createCase
- [API 07 · Financial operations](OP07.md) · draftInvoice, issueInvoice, allocatePayment, openDispute, creditInvoice, recordExpense, createPurchase, closePeriod, getRefundCapacity
- [API 08 · Calls and reception](OP08.md) · startIntake, saveRecap
- [API 09 · Additional professions](OP09.md) · reserveStock, fulfilOrder, receiveReturn, prepareRemedy
- [API 10 · Operations and exit](OP10.md) · getBudget, suspendDispatch, prepareClosure

## Referenced from
[Four critical traces and contract corrections](../sprints/CONTRACT-REVIEW.md) · [Low-level design](../architecture/LLD.md) · [Interface contracts](../API.md) · [API conventions and transport bindings](README.md)
