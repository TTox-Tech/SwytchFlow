# Fix log

Every fix, newest first. Add the entry in the same pull request as the fix.

| # | Date | What broke | Cause | Fix and check | Lesson |
|---|---|---|---|---|---|
| S-3 | 2026-12-28 | No check ran on a pull request | The Windows test command ended in a colon, and YAML read it as a key | Quoted it; the run lists every job | Look at the first run of a changed workflow. No checks is not the same as green |
| S-2 | 2026-12-28 | A draft could be approved weeks after it was written | Nothing limited how long it waited | It expires after 24 hours and a person can renew it; `a_draft_expires_after_a_day_and_only_a_person_renews_it` | An approval is about a moment as well as a text |
| S-1 | 2026-12-28 | Lists slowed down with every contact | Each record was encrypted by itself, so every screen opened all of them | One encrypted database with indexes; `a_screen_asks_the_same_number_of_questions_for_any_amount_of_data` | Count the questions a screen asks, not only how long it takes on a small file |
