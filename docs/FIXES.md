# Fix log

Every fix, newest first. Add the entry in the same pull request as the fix.

| # | Date | What broke | Cause | Fix and check | Lesson |
|---|---|---|---|---|---|
| S-10 | 2027-01-02 | The nightly package scan failed on two packages in the lockfile, `zbus` and `zvariant` | `keyring` 3 lists them for an option we never used, and it can't move to the fixed versions | `keyring-core` with one store per system. CI opens an entry saved the old way on Linux and Windows, and checks that a locked keychain is an error | An optional package still has to be kept safe, so choose crates that don't bring it |
| S-8 | 2026-12-29 | A second window marked a live send as interrupted | Startup assumed every sender had stopped | Send and recovery take the same OS lease. Two connections now keep the first receipt | A sending row alone does not prove a crash |
| S-7 | 2026-12-29 | An old window could approve a later review of identical text | The review hash only used the draft ID, contact ID and content | Give every waiting review a fresh value. Tests for reverted edits, expiry and recovery failed first | The same words can need a different decision |
| S-6 | 2026-12-29 | Blank window before business setup on Linux | WebKit reported `C`, which `Intl.Locale` rejects while loading the calendar | Calendar and setup share an English fallback. The browser test failed before the fix and now checks C, India, UK and US defaults | Test desktop language values before first render |
| S-5 | 2026-12-29 | The Windows installer did not build on GitHub | The step ran in Git Bash, whose small Perl comes first and lacks what OpenSSL's build needs | The step runs in PowerShell, like the Windows tests; the `installers` run shows it | On Windows, the shell decides which tools a build finds |
| S-4 | 2026-12-28 | The browser test failed at times when it dragged a task in the calendar | It measured the task one frame before the calendar went back to its scroll position | It waits for the scroll first. With frames slowed by 150 ms it failed every time before, and passes now | Slow the frames down to find out whether a test is racing the page |
| S-3 | 2026-12-28 | No check ran on a pull request | The Windows test command ended in a colon, and YAML read it as a key | Quoted it; the run lists every job | Look at the first run of a changed workflow. No checks is not the same as green |
| S-2 | 2026-12-28 | A draft could be approved weeks after it was written | Nothing limited how long it waited | It expires after 24 hours and a person can renew it; `a_draft_expires_after_a_day_and_only_a_person_renews_it` | An approval is about a moment as well as a text |
| S-1 | 2026-12-28 | Lists slowed down with every contact | Each record was encrypted by itself, so every screen opened all of them | One encrypted database with indexes; `a_screen_asks_the_same_number_of_questions_for_any_amount_of_data` | Count the questions a screen asks, not only how long it takes on a small file |
