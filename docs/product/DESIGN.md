# Approved design

The owner approved mockup A, "Desk", on 28 December 2026. This page says what the app must keep from
it. Pictures and behaviour are in the mockup itself.

**Open it:** serve [mockup/](mockup/) with any static server, for example
`python3 -m http.server -d docs/product/mockup`, and open the address it prints. The owner also has a
[private link](https://claude.ai/artifact/4nakkvZWTNYsBsxM5Lezv4).

It is a drawing that can be clicked. All data is made up, and nothing is sent or connected. The agent
jobs, phone pairing and sign-in are staged.

## 1. What the owner decided

- The look and structure of Desk on a computer.
- On a phone held upright: no sliding row of icons, and no feature left out.
- Three ways to use a phone: paired with the desktop app, the app on the phone alone, and signing in
  online.
- The assistant panel can be made wider or narrower. It is never a fixed width.
- A "Go agentic" button opens the complete agentic view.
- It must look mature and must not look machine-made. Navigation should be familiar and easy to guess.

Everything else on this page is our choice within that, and the owner can change it.

## 2. Rules for every screen

| Rule | Detail |
|---|---|
| Orange means the main action | One per page. Other strong buttons, such as Add, are dark |
| Approve sits with the message | The "Approve and send" switch shows only next to the full text being approved. It never floats over the page |
| Lines, not boxes | Lists and hairlines carry a page. A box is for something to decide on |
| Undo before asking | Everyday changes happen at once, with undo for 5 seconds. Sending and permanent erase wait for a person |
| Plain words | Buttons are verbs. Empty pages say what to do next |
| Our own icons | [mockup/icons.js](mockup/icons.js), 24 px grid, round line, one solid part in orange. Always with a label in menus |
| No other company's logo | Name the app in words and use our icon for its kind |
| Light and dark | Both are designed. Colours are the variables at the top of [mockup/a.css](mockup/a.css) |
| Type | Anek Latin, with Anek Devanagari for Hindi. Both are free to bundle under the SIL Open Font License |

## 3. The frame on a computer

- **Left menu, dark, with words.** Groups: everyday, Customers, Money, Work smarter. Groups fold,
  records can be pinned, and the menu can shrink to icons.
- **Top bar.** Search and commands (Ctrl K), Add, recent, alerts, help, Assistant.
- **Page.** Fills the rest and adjusts to its own width, so it stays usable beside a wide panel.
- **Side panel.** Either the assistant or a quick look at a record.

| Section | What it must do |
|---|---|
| Today | Month goal, what waits for you, tasks, meetings, set-up list. Sections can be reordered or hidden |
| Approvals | List beside the full message, who asked and why. Approve, edit, shorten or skip |
| Inbox | All channels in one list, the conversation, and the customer beside it |
| Calendar | Day, week, month |
| Tasks | By due date, with owner and linked record |
| Contacts, Companies | Table with saved views, grouping, chosen columns, bulk actions, quick look |
| Deals | Board, list and forecast. Won and Lost fold away |
| Support | Tickets with owner and state |
| Quotes and invoices, Products | From quote to paid, with late ones clear |
| Reports | What stands out first, then the charts |
| Assistant | Chat, skills, rules, activity, choice of agent |
| Automations, Campaigns, Files, Apps | As in the mockup |
| Settings | Business type, fields, stages, team and roles, alerts, look, phone and devices, plan |

A **record page** opens with one sentence on where things stand, then key facts, next step, details and
activity by date. The business can rename or hide sections, and add its own fields.

## 4. Phone

One layout up to 760 px wide.

- **Bottom bar:** four named places and More. Today, Inbox, Approvals and Deals to start with. The
  person can change the four.
- **More:** a sheet with all 17 sections in the same groups as the computer menu, then Settings, recent,
  help and "Change the bottom bar".
- Pages never slide sideways. Only the deal board and the wider calendar views move inside their own area.

| On a computer | On a phone |
|---|---|
| Drag a deal | Move button on the card |
| Drag sections of Today | Arrange, with up and down buttons |
| Many table columns | The name and one column the person picks |
| Tick boxes on rows | Select, then the bulk actions |
| Quick look beside the list | A sheet from the row's menu |
| List beside detail | List, then detail, with a way back |
| Customer beside the conversation | A sheet from the person's name |
| Hover hints | Labels |
| Menus and dialogs | Sheets from the bottom |
| Week calendar | Day view with a seven-day strip |

**Settings, Phone and devices** offers the three ways to use a phone. Sign-in and pairing need a server,
so they follow the plan in [ARCHITECTURE.md](ARCHITECTURE.md) and [TICKETS.md](TICKETS.md).

## 5. Assistant panel

- Drag its edge, or use the left and right arrow keys on the edge. Double-click resets it.
- From 300 px to 900 px, and the page always keeps at least 560 px together with the menu.
- The width is remembered. Under 940 px the panel covers the page instead, and has no edge to drag.

## 6. Agentic view

"Go agentic" sits in the panel and on the Assistant page. It fills the window. "Back to the app" returns to
the same page.

| Left | Middle | Right |
|---|---|---|
| Jobs to start, jobs running, drafts to check | The conversation | The open job, step by step, and its result |

- Under 1,100 px the middle and right become two tabs, Chat and Work.
- A job shows which step it is on, can be stopped, and keeps running when the person leaves the view.
- A job that wants to send something ends in a draft that waits for approval, with what it looked at.
  This is the same approval as everywhere else, with no shortcut.

## 7. Where the app must differ from the mockup

The mockup is not production code. [STANDARDS.md](STANDARDS.md) wins on each of these:

- **Outside text:** the mockup builds pages from HTML strings. The app shows outside text with
  `textContent` only.
- **Fonts:** the mockup loads them from Google. The app ships them, since it works offline.
- **Name:** the mockup heads the panel with the chosen agent's name. The app says "Assistant" and names
  the agent only where it is set up.
- **Touch targets:** some mockup buttons are 34 to 42 px. The app needs at least 44 px on touch.
- **Words:** all text goes in `strings.js`.
- **State:** the mockup keeps everything in memory and forgets it on reload. In the app, records, jobs and
  approvals come from the backend.

## 8. What was checked

On 28 December 2026, in Chromium only: scripted runs through the main flows on a computer size and at 360,
390 and 570 px, no page sliding sideways at those three widths, and an automatic run that clicked through
the screens at 1440 and 390 px without a script error.

Not checked: a real phone, Safari, Firefox, the app's own window, a screen reader, and a full contrast check.
