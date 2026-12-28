# Tickets: har sprint ka poora kaam

35 sprints, 134 tickets, 467 sub-tasks. Each sub-task is one atomic commit, and the line you read is its commit message. "Done when" is the check that closes the ticket.

## Phase 1: Beta: sales team roz chala sake

### Sprint 1: Records ki neev

Har business apne fields, companies aur pipelines bana sake. 

**SF-01.1 Fast encrypted store**

Done when: An email check and a middle page of contacts use an index, and an old database moves over with nothing lost.

1. `feat(store): encrypt the whole database file with SQLCipher`
2. `feat(store): add tables, foreign keys and indexes for every record`
3. `feat(store): move the old database after a backup`
4. `feat(store): keep before and after values for undo`
5. `test(store): resume a move that stops halfway`
6. `ci(windows): build and open the encrypted store`

**SF-01.2 Modules and the speed guard**

Done when: A screen makes the same number of queries for 10 rows and 1,000 rows.

1. `feat(core): split records, sales, work and outbox into modules`
2. `feat(crm): load each screen with one small page query`
3. `test(core): fail when a module imports one it may not`
4. `test(perf): count queries per screen`
5. `test(perf): fail on a full scan of a growing table`

**SF-01.3 Same standards as SwytchDrive**

Done when: A change that breaks a standard fails before review.

1. `docs(repo): add the contributor guide and pull request template`
2. `docs(repo): start the fix log and current-state page`
3. `docs(security): write the threat model for a CRM`
4. `ci(security): scan code, secrets and packages every night`
5. `feat(outbox): expire approval requests after 24 hours`

**SF-01.4 Custom fields**

Done when: A person adds a date field to deals, and it shows, sorts, searches and undoes like a built-in one.

1. `feat(crm): add typed custom field definitions`
2. `feat(crm): store and check custom values on every record`
3. `feat(crm): keep values safe when a field is renamed or removed`
4. `test(crm): cover field types, limits and undo`

**SF-01.5 Full company and contact records**

Done when: A UK sole trader can be marked as an individual with a consent note, and drafts respect it.

1. `feat(crm): give companies domain, address, phone, country and tax id`
2. `feat(crm): mark a contact as company or individual`
3. `feat(crm): record consent with source and date`
4. `feat(crm): allow several emails and phones with one main each`
5. `test(crm): block marketing drafts when consent is missing`

**SF-01.6 Several pipelines with editable stages**

Done when: A stage with deals in it can't be removed until the deals are moved.

1. `feat(crm): support more than one pipeline`
2. `feat(crm): add, rename, reorder and remove stages`
3. `feat(crm): set win chance and stale days per stage`
4. `test(crm): move deals safely when a stage goes away`

**SF-01.7 One timeline for every activity**

Done when: A call, a note, a sent email and a stage change appear in the right order on one record.

1. `feat(crm): add calls and meetings as activities`
2. `feat(crm): build one timeline from notes, tasks, drafts and history`
3. `feat(crm): page the timeline for long histories`
4. `test(crm): keep timeline order across time zones`

**SF-01.8 Backup and safe upgrades**

Done when: A backup made before an upgrade opens on a second computer with the passphrase.

1. `feat(store): version the database and run upgrades in one transaction`
2. `feat(store): back up before every upgrade`
3. `feat(backup): export one encrypted backup file`
4. `feat(backup): restore after checking the file`
5. `test(backup): refuse a damaged or wrong-passphrase file`

### Sprint 2: Naya look aur dhaancha

Chuna hua mockup asli app ban jaye. Pehle chahiye: Aap mockup chunein.

**SF-02.1 Design base from the chosen mockup**

Done when: No screen uses a colour, size or font outside the tokens, in light or dark.

1. `style(ui): add type, colour, spacing and depth tokens`
2. `style(ui): bundle the chosen fonts with their licences`
3. `style(ui): restyle buttons, fields, chips and menus`
4. `test(ui): check contrast in both themes`

**SF-02.2 Icon pack**

Done when: Every menu item, record type, activity, app kind and status has its own icon.

1. `feat(icons): draw navigation and record icons`
2. `feat(icons): draw activity, status and money icons`
3. `feat(icons): draw app category and agent icons`
4. `test(icons): fail when a screen names a missing icon`

**SF-02.3 App frame**

Done when: Every place is reachable in two clicks or one shortcut.

1. `feat(ui): add the sidebar with groups and collapse`
2. `feat(ui): add the top bar with search and quick add`
3. `feat(ui): add a command palette`
4. `feat(ui): remember the last place, width and open panels`
5. `feat(ui): let the assistant panel be dragged wider or narrower`

**SF-02.4 Shared parts for every screen**

Done when: Lists, record pages and side panels look and behave the same everywhere.

1. `feat(ui): add a data table with sort, resize and keyboard moves`
2. `feat(ui): add the record page layout`
3. `feat(ui): add the side panel and dialogs`
4. `feat(ui): add empty, loading, error and offline states`
5. `test(ui): run axe and overflow checks on every part`

**SF-02.5 Phone layout**

Done when: Every page and action on the desktop is reachable at 360 px wide with one thumb.

1. `feat(ui): add the phone bar with four places and a full menu`
2. `feat(ui): turn tables, records and dialogs into phone pages`
3. `test(ui): fail when a desktop action is missing on a phone`

### Sprint 3: AI chat, Gmail aur Calendar asli mein

Chat se draft bane, aapki haan ke baad test email aur meeting jaye. Pehle chahiye: Aapka computer online, test Gmail.

**SF-03.1 Swytchcode connection**

Done when: The Apps page shows who is signed in and whether Gmail and Calendar are ready.

1. `feat(apps): show Swytchcode sign-in state`
2. `feat(apps): connect and disconnect an app from the Apps page`
3. `docs(kb): record the real method names found`
4. `fix(apps): explain each connection failure in plain words`

**SF-03.2 Gmail send after approval**

Done when: Approving twice sends one email, and a lost answer shows "not sure".

1. `feat(policy): allow only the Gmail send method`
2. `feat(outbox): send an approved email through Swytchcode`
3. `feat(outbox): read provider status as well as exit code`
4. `test(outbox): prove one send per approval with a fake provider`

**SF-03.3 Calendar meeting after approval**

Done when: A meeting approved before a crash is found again, not made twice.

1. `feat(policy): allow only the Calendar create and read methods`
2. `feat(outbox): create the event with our own id`
3. `feat(outbox): look the event up after a lost answer`
4. `feat(ui): show guests, time zone and invite choice before approval`

**SF-03.4 Hermes works in the CRM**

Done when: The chat answers from CRM data and drafts an email with a real model.

1. `feat(assistant): start Hermes with only our tools`
2. `feat(assistant): show each step the assistant takes`
3. `feat(assistant): open the record or draft from a chat answer`
4. `feat(assistant): add the full agentic view with jobs that can be stopped`
5. `test(assistant): run the first ten CRM tasks with a real model`

### Sprint 4: Contacts aur companies

Hazaaron contacts mein se sahi log turant milein. Pehle chahiye: S1, S2.

**SF-04.1 Contact and company lists**

Done when: 10,000 contacts scroll and filter without a visible wait.

1. `feat(contacts): show contacts in the shared table with chosen columns`
2. `feat(companies): add the companies list and page`
3. `feat(search): search across all records with keyboard results`
4. `perf(crm): keep lists fast at 10,000 contacts`

**SF-04.2 Filters and saved views**

Done when: "No reply in 14 days, in Pune" can be saved and opened again.

1. `feat(views): filter by any field with and/or`
2. `feat(views): save, rename, pin and remove views`
3. `feat(views): add ready-made views per business type`
4. `test(views): cover filters on custom fields`

**SF-04.3 Record page**

Done when: One page shows who they are, what happened and what is next.

1. `feat(contacts): add the contact page with timeline and next step`
2. `feat(contacts): edit fields in place with undo`
3. `feat(contacts): link people to companies and deals with a role`
4. `feat(contacts): log a call or meeting in one step`

**SF-04.4 Bulk work and duplicates**

Done when: Merging two contacts keeps every note and deal, and can be undone.

1. `feat(contacts): tag, assign a source and edit many at once`
2. `feat(contacts): find likely duplicates`
3. `feat(contacts): merge two records field by field`
4. `test(contacts): undo a merge fully`

### Sprint 5: Deals aur pipeline

Kaunsa sauda kahan atka hai, ek nazar mein. Pehle chahiye: S1, S2.

**SF-05.1 Pipeline board**

Done when: A deal can be moved by mouse, touch or keyboard, and totals follow.

1. `feat(deals): rebuild the board with totals per stage`
2. `feat(deals): choose what a card shows`
3. `feat(deals): flag stale deals and deals with no next step`
4. `test(deals): cover mouse, touch and keyboard moves`

**SF-05.2 Deal page**

Done when: Everything about one deal is on one page.

1. `feat(deals): add the deal page with stage bar and timeline`
2. `feat(deals): link several people with roles`
3. `feat(deals): ask for a reason when a deal is lost`
4. `feat(deals): set an expected close date`

**SF-05.3 List and forecast views**

Done when: The month's forecast equals the sum of its deals times their win chance.

1. `feat(deals): add the list view with inline edit`
2. `feat(deals): add a forecast by month`
3. `feat(deals): show totals per currency without mixing them`
4. `test(deals): check forecast maths and rounding`

**SF-05.4 Several pipelines on screen**

Done when: A business can run sales and service side by side.

1. `feat(deals): switch between pipelines`
2. `feat(deals): edit pipelines and stages in Settings`
3. `feat(deals): move a deal to another pipeline`

### Sprint 6: Aaj ka kaam

Subah app kholte hi pata ho ki pehle kya karna hai. Pehle chahiye: S4, S5.

**SF-06.1 Better tasks**

Done when: A weekly follow-up comes back by itself with a reminder at the right time.

1. `feat(tasks): add time, priority, type and notes`
2. `feat(tasks): add repeating tasks`
3. `feat(tasks): snooze and reschedule from anywhere`
4. `test(tasks): cover repeats across months and clock changes`

**SF-06.2 Calendar view**

Done when: Tasks and meetings share one day, week and month view.

1. `feat(calendar): add day, week and month views`
2. `feat(calendar): drag to change time`
3. `feat(calendar): book a meeting draft from a free slot`

**SF-06.3 Reminders and notifications**

Done when: A reminder shows even when another app is in front, and never shows private text on a locked screen.

1. `feat(notify): add the notification centre`
2. `feat(notify): send desktop reminders`
3. `feat(notify): set quiet hours and what to be told about`
4. `test(notify): hide private details when asked`

**SF-06.4 Today page**

Done when: The first screen lists what is late, due, waiting for approval and going cold.

1. `feat(today): order the day by what matters first`
2. `feat(today): add one-click actions on each row`
3. `feat(today): show the assistant's morning brief as a draft`

### Sprint 7: Onboarding aur import

Naya user 10 minute mein apne data ke saath kaam shuru kare. Pehle chahiye: S1 se S6.

**SF-07.1 First-run guide**

Done when: A new person reaches their own pipeline in under ten minutes.

1. `feat(onboarding): ask business type, country, size and goal`
2. `feat(onboarding): set pipeline, fields and views from the answers`
3. `feat(onboarding): offer sample data that can be cleared`
4. `feat(onboarding): show a set-up checklist until it is done`

**SF-07.2 Onboarding for connections**

Done when: Each step can be skipped and finished later.

1. `feat(onboarding): connect Swytchcode, Gmail and Calendar step by step`
2. `feat(onboarding): pick and test the AI model`
3. `feat(onboarding): say plainly what each app will see`

**SF-07.3 Import from any CRM or Excel**

Done when: A messy 5,000-row CSV imports with a report, and one click takes it back.

1. `feat(import): read CSV and Excel files safely`
2. `feat(import): match columns by name and let the person fix them`
3. `feat(import): preview errors and duplicates before saving`
4. `feat(import): save rows in batches through a staging table`
5. `feat(import): undo a whole import`
6. `test(import): cover Hindi text, dates, phones and formula cells`

**SF-07.4 Export**

Done when: Every record can leave the app in an open format.

1. `feat(export): export any view as CSV`
2. `feat(export): export everything as one archive`
3. `test(export): neutralise cells that act as formulas`

### Sprint 8: Slack, payment link aur email tools

Roz ke messages jaldi bane, team aur payment jude. Pehle chahiye: S3, Stripe aur Razorpay test keys.

**SF-08.1 Email templates and signature**

Done when: A template fills the person's name and never sends a blank placeholder.

1. `feat(email): add templates with fields`
2. `feat(email): add signature, business address and opt-out line`
3. `feat(email): preview exactly what the customer gets`
4. `test(email): refuse unfilled placeholders`

**SF-08.2 Slack updates**

Done when: A won deal can post one approved message to a chosen channel.

1. `feat(policy): allow only the Slack post method`
2. `feat(outbox): add Slack messages as a draft kind`
3. `feat(apps): choose a channel and test it`

**SF-08.3 Payment links in test mode**

Done when: A live key is refused, and one approval makes one link.

1. `feat(policy): allow only the payment link methods`
2. `feat(outbox): add Stripe links with one-time use`
3. `feat(outbox): add Razorpay links with our reference`
4. `feat(deals): show paid or unpaid on the deal`
5. `test(outbox): refuse any live key`

**SF-08.4 Settings that make sense**

Done when: Every setting is findable by search.

1. `feat(settings): group settings by business, people, apps, AI and data`
2. `feat(settings): search inside settings`
3. `feat(settings): add profile, language, dates and number format`

### Sprint 9: Safety test aur beta installer

Linux aur Windows par install hone wala beta. Pehle chahiye: S1 se S8.

**SF-09.1 Assistant acceptance**

Done when: 27 of 30 tasks are right three times in a row.

1. `test(assistant): add the 30 CRM tasks with checks`
2. `test(assistant): run them three times and save the results`
3. `fix(assistant): correct what the runs show`

**SF-09.2 Attack and crash tests**

Done when: Zero unapproved actions and zero double sends.

1. `test(safety): add 12 tricky emails, notes and import rows`
2. `test(safety): kill the app during a send`
3. `test(safety): prove blocked calls never reach Swytchcode`

**SF-09.3 Installers**

Done when: A clean Linux and Windows machine installs, opens and removes the app.

1. `ci(release): build Linux deb, rpm and AppImage`
2. `ci(release): build the Windows installer`
3. `ci(release): add checksums, signatures and a parts list`
4. `docs(install): write install and remove steps`

**SF-09.4 Beta polish and demo**

Done when: A new person finishes the demo path without help.

1. `fix(ui): clear the bug list from the full walk-through`
2. `docs(help): add the in-app help and shortcut sheet`
3. `docs(demo): write the demo script and sample business`

## Phase 2: Paisa aur documents

### Sprint 10: Products aur quotations

Sauda se seedha saaf quotation bane. Pehle chahiye: Beta.

**SF-10.1 Product catalogue**

Done when: A price change never alters an old quote.

1. `feat(products): add products and services with price and unit`
2. `feat(products): add categories and price lists per currency`
3. `feat(products): import products from CSV`

**SF-10.2 Line items on deals**

Done when: Deal value follows its items unless a person sets it.

1. `feat(deals): add line items with quantity and discount`
2. `feat(deals): total items without rounding errors`
3. `test(deals): check totals in paise, cents and pence`

**SF-10.3 Tax for India, UK and US**

Done when: GST, VAT and sales tax show the right split for the sample cases.

1. `feat(tax): add tax rates by country with dates`
2. `feat(tax): split GST into CGST, SGST and IGST`
3. `test(tax): check worked examples for each country`

**SF-10.4 Quotes**

Done when: A quote PDF matches the screen to the paisa.

1. `feat(quotes): build a quote from a deal`
2. `feat(quotes): make a branded PDF`
3. `feat(quotes): track draft, sent, accepted and expired`
4. `feat(quotes): keep versions when a quote changes`

### Sprint 11: Invoices aur asli payment

Kisne diya, kisne nahi, sab saaf. Pehle chahiye: S10, aapki live payment ke liye alag haan.

**SF-11.1 Invoices**

Done when: Numbers never repeat or skip silently.

1. `feat(invoices): make an invoice from a quote or deal`
2. `feat(invoices): number invoices per business and year`
3. `feat(invoices): add GSTIN, HSN and VAT details`
4. `feat(invoices): cancel with a credit note`

**SF-11.2 Payment tracking**

Done when: A part payment shows the right balance.

1. `feat(payments): refresh link status from the provider`
2. `feat(payments): record cash, bank and UPI payments`
3. `feat(payments): show balance and ageing`

**SF-11.3 Reminders for late payment**

Done when: Reminders stop the moment an invoice is paid.

1. `feat(payments): draft polite reminders by lateness`
2. `feat(payments): stop reminders when paid`
3. `test(payments): never remind a paid customer`

**SF-11.4 Live payments**

Done when: Going live needs a typed confirmation and can be turned back.

1. `feat(payments): switch from test to live with clear warnings`
2. `feat(payments): limit the amount a link may carry`
3. `test(payments): keep test and live records apart`

### Sprint 12: Files, proposals aur contracts

Har kaagaz usi record par mile. Pehle chahiye: S10.

**SF-12.1 Attachments**

Done when: A file added to a deal is encrypted and opens again unchanged.

1. `feat(files): attach files to any record`
2. `feat(files): preview images and PDFs`
3. `feat(files): set size limits and show space used`
4. `test(files): check files after backup and restore`

**SF-12.2 Document templates**

Done when: A proposal fills itself from the deal.

1. `feat(docs): add proposal and contract templates`
2. `feat(docs): fill fields from the record`
3. `feat(docs): export to PDF and Word`

**SF-12.3 Attachments in emails**

Done when: The approver sees every attached file before saying yes.

1. `feat(email): attach files to a draft`
2. `feat(outbox): tie approval to each file's hash`
3. `test(outbox): void approval when a file changes`

**SF-12.4 E-signature**

Done when: A signed copy returns to the deal.

1. `feat(sign): pick a signing service and record why`
2. `feat(sign): send a document for signing after approval`
3. `feat(sign): save the signed copy and date`

## Phase 3: Automation aur gehra AI

### Sprint 13: Automation

Roz ka dohraya kaam apne aap taiyaar ho. Pehle chahiye: Beta.

**SF-13.1 Rules engine**

Done when: A rule can't start itself again in a loop.

1. `feat(auto): add triggers for new, changed and overdue records`
2. `feat(auto): add conditions with if and else`
3. `feat(auto): add actions, waits and time windows`
4. `test(auto): stop loops and runaway rules`

**SF-13.2 Rule builder**

Done when: A person makes a working rule without help.

1. `feat(auto): build rules as a readable sentence`
2. `feat(auto): test a rule on real records without changing them`
3. `feat(auto): add ready-made rules per business type`

**SF-13.3 Safety and history**

Done when: Anything leaving the app still waits for approval.

1. `feat(auto): send outside actions to Approvals`
2. `feat(auto): log every run with its reason`
3. `feat(auto): pause all rules with one switch`

**SF-13.4 Assignment and scoring**

Done when: A score always shows why.

1. `feat(leads): add a leads inbox before deals`
2. `feat(leads): score leads with visible reasons`
3. `feat(leads): set the next owner by rule`

### Sprint 14: Follow-up aur campaigns

Koi customer bhoola na jaye, koi pareshaan na ho. Pehle chahiye: S8, S13.

**SF-14.1 Follow-up sequences**

Done when: A sequence stops on reply, win, loss or opt-out.

1. `feat(seq): add steps with waits and tasks`
2. `feat(seq): approve a whole sequence for one person`
3. `feat(seq): stop on reply, outcome or opt-out`
4. `test(seq): never send after an opt-out`

**SF-14.2 Groups of people**

Done when: A live group updates when a record changes.

1. `feat(groups): add fixed and live groups`
2. `feat(groups): show who is excluded and why`
3. `feat(groups): check consent by country`

**SF-14.3 Small campaigns**

Done when: A batch stays inside daily limits and shows every recipient first.

1. `feat(campaign): send a template to a group in batches`
2. `feat(campaign): respect provider limits and quiet hours`
3. `feat(campaign): report sent, failed and opted out`

**SF-14.4 Replies by hand**

Done when: One click logs a reply and stops follow-ups.

1. `feat(email): log a reply pasted by the person`
2. `feat(email): suggest the next step from a reply`
3. `test(safety): treat pasted replies as untrusted text`

### Sprint 15: AI jo sach mein madad kare

AI samjhe, sujhaye aur har screen par saath ho. Pehle chahiye: S3, S13.

**SF-15.1 Help inside each record**

Done when: The summary links to the notes it came from.

1. `feat(assistant): summarise a record with sources`
2. `feat(assistant): suggest the next step with a reason`
3. `feat(assistant): rewrite a draft in a chosen tone`

**SF-15.2 Meetings to work**

Done when: Meeting notes become tasks a person confirms.

1. `feat(assistant): turn notes into tasks and fields`
2. `feat(assistant): prepare a brief before a meeting`
3. `feat(assistant): draft the follow-up after it`

**SF-15.3 More tools for the assistant**

Done when: Every new screen has a matching safe tool.

1. `feat(mcp): add tools for views, quotes, invoices and rules`
2. `feat(mcp): keep approve, send and delete out of reach`
3. `test(mcp): fail when a tool can send or approve`

**SF-15.4 Agent choice**

Done when: The same 30 tasks pass on each supported agent.

1. `feat(assistant): support OpenClaw with the same limits`
2. `feat(assistant): run the agent in a NemoClaw sandbox`
3. `feat(assistant): show model, cost and data shared`
4. `feat(assistant): add memory a person can read and erase`

### Sprint 16: Reports aur dashboard

Maalik ko ek nazar mein business dikhe. Pehle chahiye: S5, S11.

**SF-16.1 Report engine**

Done when: Every number opens the records behind it.

1. `feat(reports): count and total any record by any field`
2. `feat(reports): compare two periods`
3. `test(reports): match totals with hand-made samples`

**SF-16.2 Ready reports**

Done when: The usual questions need no set-up.

1. `feat(reports): add pipeline, win rate and lost reasons`
2. `feat(reports): add source, activity and response time`
3. `feat(reports): add revenue, dues and forecast against actual`

**SF-16.3 Dashboards**

Done when: A person arranges their own page.

1. `feat(dash): add, move and resize report blocks`
2. `feat(dash): set goals and show progress`
3. `feat(dash): give each business type a starting page`

**SF-16.4 Share a report**

Done when: A report can be sent without giving access to the app.

1. `feat(reports): export to PDF and CSV`
2. `feat(reports): draft a weekly report email`
3. `feat(assistant): make a report from a plain question`

## Phase 4: Online, team aur leads

### Sprint 17: Online server ki neev

Computer band ho tab bhi kaam chale. Pehle chahiye: Hosting ka kharcha manzoor.

**SF-17.1 Design and threat review**

Done when: The person approves the hosting cost and data location first.

1. `docs(server): compare hosting cost, region and limits`
2. `docs(server): write the threat model`
3. `docs(server): decide what the server can and can't read`

**SF-17.2 Accounts and businesses**

Done when: One business can never read another's data.

1. `feat(server): add accounts, sign-in and two-step login`
2. `feat(server): separate every business in the database`
3. `test(server): attack the wall between businesses`

**SF-17.3 Core service**

Done when: The same rules run on the desktop and the server.

1. `feat(server): serve records through one versioned API`
2. `feat(server): run the same outbox and approval rules`
3. `feat(server): limit rates and log without private data`

**SF-17.4 Run it properly**

Done when: A restore drill passes before any real user.

1. `ci(server): deploy to a test environment`
2. `feat(server): add health checks and alerts`
3. `test(server): restore from backup on a clean machine`

**SF-17.5 Sign in from any browser**

Done when: A phone browser opens the same business after sign-in, and signing out leaves nothing behind.

1. `feat(web): serve the same screens to signed-in people`
2. `feat(web): sign in with a passkey or password and a second step`
3. `feat(web): install the web app on a phone's home screen`
4. `test(web): keep no customer data on a signed-out phone`

### Sprint 18: Sync

Do computers par ek hi data. Pehle chahiye: S17.

**SF-18.1 Sync engine**

Done when: Two offline edits both survive or ask the person.

1. `feat(sync): record changes in an ordered log`
2. `feat(sync): send and receive only what changed`
3. `feat(sync): settle clashes field by field`
4. `test(sync): break the network at every step`

**SF-18.2 Local first**

Done when: The app works fully offline.

1. `feat(sync): queue changes while offline`
2. `feat(sync): show sync state in plain words`
3. `feat(sync): keep local-only mode for people who want it`

**SF-18.3 Devices**

Done when: A lost laptop can be cut off.

1. `feat(devices): list signed-in devices`
2. `feat(devices): sign out and wipe one device`
3. `test(devices): refuse a removed device`

**SF-18.4 Pair a phone with the desktop app**

Done when: A scanned code works once for two minutes, and both screens show the same number.

1. `feat(pair): show a one-time code on the desktop`
2. `feat(pair): give each phone its own key and permissions`
3. `feat(pair): pass messages through the server without reading them`
4. `test(pair): refuse an old, copied or removed phone`

### Sprint 19: Team

Poori team saath kaam kare, sabko sirf apna dikhe. Pehle chahiye: S18.

**SF-19.1 People and roles**

Done when: A salesperson can't export the whole customer list.

1. `feat(team): invite and remove people`
2. `feat(team): add owner, manager, member and viewer roles`
3. `feat(team): choose who sees which records`
4. `test(team): try every action with every role`

**SF-19.2 Working together**

Done when: A mention reaches the right person once.

1. `feat(team): give records an owner and followers`
2. `feat(team): add comments and mentions`
3. `feat(team): hand over everything when someone leaves`

**SF-19.3 Approvals for teams**

Done when: The writer of a large quote can't approve it alone.

1. `feat(approvals): set who approves what`
2. `feat(approvals): ask a second person above a limit`
3. `feat(approvals): keep a record of each decision`

**SF-19.4 Team reports**

Done when: Each manager sees only their team.

1. `feat(reports): report by person and team`
2. `feat(reports): set team goals`
3. `feat(leads): share leads in turn`

### Sprint 20: Leads apne aap aayein

Website aur ads se lead seedha app mein. Pehle chahiye: S17.

**SF-20.1 Website forms**

Done when: Spam stays out without annoying real people.

1. `feat(forms): build a form and copy its code`
2. `feat(forms): record consent with each entry`
3. `feat(forms): block spam and floods`

**SF-20.2 Leads from other apps**

Done when: The same lead arriving twice makes one contact.

1. `feat(leads): receive signed webhooks`
2. `feat(leads): connect Meta lead ads`
3. `feat(leads): connect Calendly bookings`
4. `test(leads): accept a repeated event only once`

**SF-20.3 Booking page**

Done when: A customer can't book a taken slot.

1. `feat(booking): share free times`
2. `feat(booking): confirm, move and cancel`
3. `feat(booking): add the visitor as a contact`

**SF-20.4 Lead speed**

Done when: The owner is told within a minute.

1. `feat(leads): alert the owner at once`
2. `feat(leads): draft the first reply for approval`
3. `feat(reports): show time to first reply`

### Sprint 21: WhatsApp aur ek inbox

Sab baatein ek jagah. Pehle chahiye: S17, Meta business account.

**SF-21.1 WhatsApp connection**

Done when: Set-up tells the person each step that Meta needs.

1. `feat(whatsapp): connect a business number`
2. `feat(whatsapp): receive messages on the server`
3. `feat(whatsapp): show the 24-hour reply window`

**SF-21.2 WhatsApp sending**

Done when: Cost shows before approval.

1. `feat(whatsapp): send approved replies and templates`
2. `feat(whatsapp): estimate message cost`
3. `feat(whatsapp): honour stop requests at once`

**SF-21.3 One inbox**

Done when: Every conversation has an owner and a state.

1. `feat(inbox): join WhatsApp and email threads`
2. `feat(inbox): assign, snooze and close`
3. `feat(inbox): add saved replies`

**SF-21.4 AI in the inbox**

Done when: A customer message can never trigger a send.

1. `feat(assistant): draft replies from CRM facts`
2. `feat(assistant): sort messages by need`
3. `test(safety): attack the inbox with tricky messages`

### Sprint 22: Gmail ke jawab padhna

Customer ka jawab apne aap record par. Pehle chahiye: S17, Google ki manzoori.

**SF-22.1 Google approval**

Done when: The request asks for the least access that works.

1. `docs(google): choose the access and explain why`
2. `docs(google): prepare the policy page and review video`
3. `docs(google): file the request after the owner agrees`

**SF-22.2 Read replies**

Done when: Only mail with known contacts is saved.

1. `feat(email): fetch mail with saved contacts only`
2. `feat(email): match replies to deals`
3. `feat(email): keep private mail out by rule`

**SF-22.3 Two-way calendar**

Done when: A meeting moved in Google moves here.

1. `feat(calendar): read changes from Google Calendar`
2. `feat(calendar): show busy times without details`
3. `test(calendar): cover moves, cancels and time zones`

## Phase 5: Har tarah ke apps

### Sprint 23: Microsoft

Outlook aur Teams wale office bhi chalayein. Pehle chahiye: S22.

**SF-23.1 Microsoft sign-in**

Done when: A person can connect and leave cleanly.

1. `feat(ms): connect a Microsoft account`
2. `feat(ms): ask for the least access`
3. `feat(ms): disconnect and forget tokens`

**SF-23.2 Outlook mail and calendar**

Done when: The Gmail tests pass on Outlook too.

1. `feat(ms): send approved mail through Outlook`
2. `feat(ms): create and read meetings`
3. `test(ms): run the shared mail and calendar tests`

**SF-23.3 Teams**

Done when: One approved message reaches the chosen channel.

1. `feat(ms): post to a Teams channel`
2. `feat(ms): add Teams links to meetings`

### Sprint 24: Hisaab aur purane CRM

Dobara entry nahi, purana data saath aaye. Pehle chahiye: S11.

**SF-24.1 Accounting apps**

Done when: An invoice reaches the books once.

1. `feat(books): connect Xero`
2. `feat(books): connect QuickBooks`
3. `feat(books): export for Tally`
4. `test(books): never post an invoice twice`

**SF-24.2 Move from another CRM**

Done when: Counts match before and after.

1. `feat(move): bring data from HubSpot`
2. `feat(move): bring data from Pipedrive`
3. `feat(move): bring data from Zoho CRM`
4. `feat(move): show a matching report`

**SF-24.3 Online stores**

Done when: An order updates the customer's record.

1. `feat(shop): connect Shopify`
2. `feat(shop): connect WooCommerce`
3. `feat(shop): show orders on the timeline`

### Sprint 25: Apna plugin system

Naya app jodna aasaan ho. Pehle chahiye: S17.

**SF-25.1 Connector kit**

Done when: A new app passes the same safety tests as Gmail.

1. `feat(kit): describe an app in one file`
2. `feat(kit): run shared safety tests on it`
3. `docs(kit): write a guide with one full example`

**SF-25.2 Public API**

Done when: A key can do only what it was given.

1. `feat(api): add keys with limited rights`
2. `feat(api): send signed webhooks out`
3. `docs(api): publish the reference`

**SF-25.3 Calls and SMS**

Done when: India's sender rules are checked first.

1. `docs(calls): compare providers and country rules`
2. `feat(calls): click to call and log it`
3. `feat(sms): send approved SMS where allowed`

## Phase 6: Launch quality

### Sprint 26: Privacy aur enterprise security

Bade client ke security sawaal pass hon. Pehle chahiye: S19.

**SF-26.1 Data rights**

Done when: An erased person is gone from records, history and backups by a set date.

1. `feat(privacy): erase a person everywhere`
2. `feat(privacy): export all data about a person`
3. `feat(privacy): set how long data is kept`
4. `test(privacy): search every store after erasing`

**SF-26.2 Enterprise sign-in**

Done when: An admin can force the company's own login.

1. `feat(auth): add single sign-on`
2. `feat(auth): enforce two-step login`
3. `feat(auth): set session length and allowed networks`

**SF-26.3 Audit**

Done when: Every sensitive action shows who, what and when.

1. `feat(audit): export the audit log`
2. `feat(audit): detect a changed log`
3. `feat(audit): alert on unusual exports`

**SF-26.4 Outside review**

Done when: High findings are fixed before launch.

1. `docs(security): prepare the scope for a paid test`
2. `fix(security): fix what the review finds`
3. `docs(security): answer the common client questions`

### Sprint 27: Tez, sabke liye, Hindi mein

Bada data, har user, dono bhaasha. Pehle chahiye: S16.

**SF-27.1 Speed at scale**

Done when: 100,000 contacts open within a second on a normal laptop.

1. `perf(crm): measure with 100,000 contacts`
2. `perf(crm): fix the slowest screens`
3. `test(perf): fail the build when speed drops`

**SF-27.2 Access for everyone**

Done when: The main path works by keyboard and screen reader.

1. `fix(a11y): test with a screen reader`
2. `fix(a11y): support 200 percent zoom and less motion`
3. `docs(a11y): publish what works and what doesn't`

**SF-27.3 Languages**

Done when: No text is cut in Hindi.

1. `feat(i18n): move all text to language files`
2. `feat(i18n): add Hindi`
3. `feat(i18n): show Indian, UK and US number styles`

### Sprint 28: Mac aur mobile

Jahan aap, wahan app. Pehle chahiye: S18, Apple aur Google developer accounts.

**SF-28.1 Mac app**

Done when: macOS opens it without a warning.

1. `ci(mac): build for Apple and Intel chips`
2. `ci(mac): sign and notarise`
3. `fix(mac): fit menus, shortcuts and keychain`

**SF-28.2 Mobile app**

Done when: Approve, call and note work with one hand.

1. `feat(mobile): add today, search and record pages`
2. `feat(mobile): approve drafts with a fingerprint`
3. `feat(mobile): get push alerts without private text`

**SF-28.3 Mobile extras**

Done when: A visiting card becomes a contact the person checks.

1. `feat(mobile): scan a card`
2. `feat(mobile): record a voice note as text`
3. `feat(mobile): log a call after it ends`

### Sprint 29: Plan, billing aur support

Log khareed sakein aur madad pa sakein. Pehle chahiye: Aap daam tay karein.

**SF-29.1 Plans**

Done when: The person decides prices before this starts.

1. `docs(price): compare prices in India, UK and US`
2. `feat(plans): add free, trial and paid limits`
3. `feat(plans): never lock a person out of their data`

**SF-29.2 Billing**

Done when: A failed payment gives time and clear notice.

1. `feat(billing): take payment in INR, GBP and USD`
2. `feat(billing): change, cancel and refund a plan`
3. `test(billing): cover upgrades, failures and taxes`

**SF-29.3 Help and feedback**

Done when: A problem report shows what it contains before sending.

1. `feat(help): add searchable help and short tours`
2. `feat(help): report a problem with details the person sees`
3. `feat(updates): update the app with signed files`

### Sprint 30: Launch

Asli customers ke liye taiyaar. Pehle chahiye: Sab kuch, aur aapki aakhri haan.

**SF-30.1 Pilot**

Done when: Three real businesses use it for a week.

1. `test(pilot): run with one business in each country`
2. `fix(pilot): fix what stops them`
3. `docs(pilot): record results honestly`

**SF-30.2 Legal and brand**

Done when: No launch text claims more than the build does.

1. `docs(legal): prepare terms, privacy and data agreement for a lawyer`
2. `docs(brand): get the name checked`
3. `docs(brand): get written logo permissions`

**SF-30.3 Website and store pages**

Done when: Every claim links to something true.

1. `docs(site): write the product pages`
2. `docs(site): add the security and status pages`
3. `docs(site): list on app stores after approval`

**SF-30.4 Final gate**

Done when: Every item is green or signed off by the owner.

1. `test(release): run all acceptance tests on release files`
2. `docs(release): write notes and the rollback plan`
3. `ci(release): publish after the owner's yes`

## Phase 7: Creator OS: ek campaign, har platform

### Sprint 31: Content studio

Ek content se har platform ka alag version bane. Pehle chahiye: S9.

**SF-31.1 Campaign and master content**

Done when: One explainer holds its video, message, link and goal in one place.

1. `feat(creator): add campaigns and master content`
2. `feat(creator): store each media file once by its hash`
3. `feat(creator): ask about rights, music and AI use`
4. `feat(creator): list campaigns with their status`

**SF-31.2 A version for each platform**

Done when: Changing the LinkedIn text leaves the Instagram text alone.

1. `feat(creator): add a version per platform and format`
2. `feat(creator): count text the way each platform does`
3. `feat(creator): let the assistant write each version in your voice`
4. `test(creator): warn when two versions are nearly the same`

**SF-31.3 Platform rules and preview**

Done when: A 4-minute video marked as a Short is stopped with a clear reason.

1. `feat(rules): keep each platform's limits in one dated file`
2. `feat(rules): check length, size, shape and text before approval`
3. `feat(creator): preview each post as the platform shows it`
4. `feat(creator): export text and files to post by hand`
5. `test(rules): cover the edge of every limit`

### Sprint 32: Video aur picture ke format

Lambe video se Reel, Short aur square apne aap bane. Pehle chahiye: S31, FFmpeg licence ka faisla.

**SF-32.1 Video tool**

Done when: A stopped render continues or restarts cleanly and never touches the original.

1. `docs(media): record the FFmpeg build, licence and encoder choice`
2. `feat(media): render on the computer with progress and cancel`
3. `feat(media): reuse a finished file when nothing changed`
4. `test(media): survive a full disk and a broken file`

**SF-32.2 Cut and crop**

Done when: A person picks 45 seconds and sees it vertical before rendering.

1. `feat(media): trim a clip and choose its best moments`
2. `feat(media): crop with a movable focus point`
3. `feat(media): fit wide video in a tall frame`
4. `feat(media): add start and end cards in brand colours`

**SF-32.3 Captions and covers**

Done when: A wrong word is fixed once and is right in every version.

1. `feat(media): make a transcript in English and Hindi`
2. `feat(media): edit captions and burn or attach them`
3. `feat(media): make a cover picture for each version`
4. `test(media): keep captions in time after a cut`

### Sprint 33: YouTube aur Instagram par asli post

Aapki haan ke baad post sach mein live ho. Pehle chahiye: S32, S3, test channel aur Meta app.

**SF-33.1 Connect accounts**

Done when: The app names the account and what it can do before connecting.

1. `feat(connect): connect a YouTube channel`
2. `feat(connect): connect an Instagram account and its page`
3. `feat(connect): show account health and disconnect`
4. `docs(connect): write set-up steps for Google and Meta`

**SF-33.2 Approve and post**

Done when: One screen approves the exact post, account and time for each platform.

1. `feat(creator): approve platforms one by one or together`
2. `feat(youtube): upload in parts, with title, cover and time`
3. `feat(instagram): post reels, pictures and carousels`
4. `feat(creator): ask again after any change`

**SF-33.3 Never post twice**

Done when: After a crash in the middle, the app finds the live post and does not post again.

1. `feat(creator): give every placement its own state`
2. `feat(creator): look for the live post when unsure`
3. `test(creator): cut the network at every step`
4. `test(creator): keep other platforms going when one fails`

### Sprint 34: LinkedIn, X, Facebook aur Threads

Baaki sab platform bhi usi campaign se. Pehle chahiye: S33, LinkedIn app, X credit.

**SF-34.1 LinkedIn**

Done when: A profile post and a PDF post go live from a test account.

1. `feat(linkedin): post text, pictures, video and PDF to a profile`
2. `feat(linkedin): post to a company page once approved`
3. `test(linkedin): cover an expired sign-in`

**SF-34.2 X with cost control**

Done when: The price shows before approval, and the monthly limit stops the next post.

1. `feat(x): post text, pictures, video and threads`
2. `feat(x): show the cost and keep a monthly limit`
3. `test(x): stop near-copies of an earlier post`

**SF-34.3 Facebook Page and Threads**

Done when: Each gets its own version, not a copy.

1. `feat(facebook): post and time posts on a page`
2. `feat(threads): post text, pictures and video`
3. `test(connect): run the same contract tests on every platform`

### Sprint 35: Calendar, recipe aur results

Mahine ka content ek nazar mein, aur kis post se lead aayi. Pehle chahiye: S34, S13, computer band ho to S17.

**SF-35.1 Content calendar**

Done when: Moving a post to Friday asks for approval again only if its time was approved.

1. `feat(creator): show a month and week calendar`
2. `feat(creator): move posts and spot clashes`
3. `feat(creator): ask before posting late`
4. `perf(creator): load a month in one query`

**SF-35.2 Recipes**

Done when: A new explainer fills five platforms from one saved recipe.

1. `feat(creator): save which format goes to which platform`
2. `feat(creator): start a campaign from a recipe`
3. `feat(creator): suggest times from your own results`

**SF-35.3 Results and leads**

Done when: A lead shows the exact post that brought it.

1. `feat(creator): collect views and reactions once a day`
2. `feat(creator): make one tracked link per post`
3. `feat(creator): turn a comment into a contact and task`
4. `test(creator): show each platform's numbers apart`
