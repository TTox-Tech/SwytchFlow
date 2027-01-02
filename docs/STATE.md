# Current state

What works today, how we know, and what nobody has checked. Update it when that changes.

**29 December 2026 · Linux desktop check (S-6).** Verified the SHA-256 sums from
[run 52458339130](https://github.com/TTox-Tech/SwytchFlow/actions/runs/52458339130).
The AppImage from `53fcf1b` could not mount through FUSE here. In extract-and-run mode
on an isolated CachyOS X11 display it opened a blank window with language `C`.
With US English set for that process, the same binary opened business setup.
The source fix handles an invalid language in the calendar and setup. Browser tests
cover C, India, UK and US currency defaults. On the same display, the local desktop
build of `e65dc27` opened [setup](screenshots/s6/fixed.png) with language C. Tab and
Enter completed setup and the [calendar](screenshots/s6/calendar.png) opened with
sample records. A rebuilt AppImage still needs a check with C.

In a temporary home with sample data, we created a business, contact and deal, dragged
the deal from New to Talking, set a task for an hour later, imported two CSV contacts
and checked the export ZIP. We created and restored an encrypted backup, closed the
window and reopened it. The deal was still in Talking with its contact and amount.
This did not test delivery of a desktop notification or a physical phone.

| Capability | State | Evidence | Not checked |
|---|---|---|---|
| Contacts, deals, tasks, notes, custom fields | Works | Store tests, browser smoke test | |
| Companies: list, page, their people and deals | Works | Store tests, browser smoke test | |
| Filters by any field, saved views, chosen columns | Works | Store tests for each kind of rule, browser smoke test | |
| Changing many contacts, finding and merging duplicates | Works | Store tests compare every row before a merge and after its undo | Up to 1,000 ticked contacts at once; "all that match" can't be ticked yet. Merging companies |
| Lists at 10,000 contacts and 10,000 deals | Slowest list 62 ms in an unoptimised build | Store test with a time limit | A real computer |
| Deal board, list and one page per deal, on several pipelines | Works | Store tests; the smoke test moves deals by mouse, keyboard and touch | A real phone |
| Forecast by month | Works | Store tests for rounding, very large amounts and each currency | A step has no win chance until somebody sets one, and its deals are then left out of "Likely" |
| Consent, several addresses, company details | Works | Store tests, browser smoke test | |
| Calls, meetings and a timeline per contact and per deal | Works | Store tests across time zones, browser smoke test | |
| Tasks with a time, a kind and a repeat; Today page | Works | Store tests, browser smoke test | |
| Calendar by day, week and month | Works | Store test with 10,000 tasks (27 ms); the smoke test moves a task by mouse | Moving by finger: a tap opens the editor instead. An invitation can't be dragged |
| Reminders in the app and on the desktop | The list in the app works | Store tests, browser smoke test | A real desktop reminder on Linux or Windows. Nothing is shown while the app is closed |
| Morning brief | Works in tests | The smoke test checks what is asked of the assistant | The answer of a real model. It is written on a click, not by itself |
| History and undo | Works | Store tests | |
| Encrypted database | Works on Linux | Store tests; 3,000 contacts opened in milliseconds in a container | A real computer |
| Backup to one file, restore, copy before an upgrade | Works in tests | Store tests with another key, eight kinds of bad file and a broken upgrade | A file from a real second computer |
| Import from .csv and .xlsx, with a check before anything is saved | Works in tests | Store tests with both kinds of file, bad files and a second import of the same list; 5,000 rows in 2.7 s in an unoptimised build | Files saved by a real Excel, HubSpot, Zoho or Google Contacts. The old .xls is refused. Undo is refused once an imported record was changed |
| Export of a list, or of everything, for other programs | Works in tests | Store tests read the files back | Opening them in a real Excel |
| First choice, sample data and the set-up list | Works | Store tests, browser smoke test | Connecting Gmail or Calendar from the list: neither is connected yet |
| [Agentic workspace](product/WORKSPACE-REVIEW.md) | Chat and draft retained across focus changes, Settings icons and usage details | Browser fixtures, keyboard and both themes | Native window, live provider balance and model switching |
| Frame: menu, one search, resizable assistant panel | Works in tests | Browser smoke test, in both themes | Dragging in the real window |
| Installers: .deb, .rpm, AppImage and a Windows setup file | The .deb installs, opens and is removed, and the records stay | `installers.yml` does this on every change to them, on Ubuntu and on Windows | The .rpm and a normal FUSE launch of the AppImage remain unchecked. Nothing is signed, so Windows warns. No parts list (SBOM) yet. Updating from inside the app is off |
| Phone layout, 360 px and up | Works in tests | Smoke test compares the actions on each page with the computer layout | A real phone; there is no phone app or online version yet |
| Move from the first file format | Works in tests | Store tests, also when it is cut off halfway | A file made on a real computer |
| Approvals with a 24-hour limit | Each edit, renewal or return to review needs a fresh decision (S-7) | Store tests for stale reviews, including reverting an edit | Real provider send |
| Recovery during a send | A second window cannot recover a live send (S-8) | Two database connections and a send callback | Live provider and second desktop process |
| Sending an email or booking a meeting | Not connected | An approved draft answers "Gmail is not connected yet" | |
| Desktop setup | Existing Swytchcode or a verified private download. Hermes and OpenClaw reuse prompt. Other tools listed only | Linux x64 archive matched the sidecar byte for byte. Browser checks with a test backend | Real OAuth, Windows, ARM and live agent calls |
| Enterprise contact files | Salesforce opt-out (S-9) and SAP person columns in the import preview | Encrypted store checks with synthetic exports and opt-out | Live tenants and customer files |
| Assistant tools | Works in tests | Tool tests | A long session with a real model |
| Windows | Only the database is tested there | The `windows` job in CI | The app window |
| Nightly security scans | Work | They run on every pull request and each night | |
