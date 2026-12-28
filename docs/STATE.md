# Current state

What works today, how we know, and what nobody has checked. Update it when that changes.

| Capability | State | Evidence | Not checked |
|---|---|---|---|
| Contacts, deals, tasks, notes, custom fields | Works | Store tests, browser smoke test | |
| Companies: list, page, their people and deals | Works | Store tests, browser smoke test | |
| Filters by any field, saved views, chosen columns | Works | Store tests for each kind of rule, browser smoke test | Views for deals come with the deal list |
| Changing many contacts, finding and merging duplicates | Works | Store tests compare every row before a merge and after its undo | Up to 1,000 ticked contacts at once; "all that match" can't be ticked yet. Merging companies |
| Lists at 10,000 contacts | Slowest list 54 ms in an unoptimised build | Store test with a time limit | A real computer |
| Several pipelines, own steps, win chance, stuck deals | Works | Store tests, browser smoke test | |
| Consent, several addresses, company details | Works | Store tests, browser smoke test | |
| Calls, meetings and one timeline per contact | Works | Store tests across time zones, browser smoke test | A deal has no page of its own yet, so its timeline is not on screen |
| History and undo | Works | Store tests | |
| Encrypted database | Works on Linux | Store tests; 3,000 contacts opened in milliseconds in a container | A real computer |
| Backup to one file, restore, copy before an upgrade | Works in tests | Store tests with another key, eight kinds of bad file and a broken upgrade | Restoring in the real window; a file from a real second computer |
| Frame: menu, one search, resizable assistant panel | Works in tests | Browser smoke test, in both themes | Dragging in the real window |
| Phone layout, 360 px and up | Works in tests | Smoke test compares the actions on each page with the computer layout | A real phone; there is no phone app or online version yet |
| Move from the first file format | Works in tests | Store tests, also when it is cut off halfway | A file made on a real computer |
| Approvals with a 24-hour limit | Works | Store tests | |
| Sending an email or booking a meeting | Not connected | An approved draft answers "Gmail is not connected yet" | |
| Assistant tools | Works in tests | Tool tests | A long session with a real model |
| Windows | Only the database is tested there | The `windows` job in CI | The app window |
| Nightly security scans | Written | They run on pull requests | Nightly runs start once the workflow is on `main` |
