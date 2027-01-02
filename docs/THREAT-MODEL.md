# Threat model

What we protect, from whom, and which guard does it. A guard without a test is marked.

## Setup on a desktop

| Risk | Guard | Evidence |
|---|---|---|
| A download supplies a different program | Fixed package, HTTPS, no redirects, release SHA-512 before extraction, bounded regular file and atomic replacement | Installer tests and an opt-in release comparison |
| An assistant name starts a program during discovery | Only check fixed names in absolute folders. Require a choice before switching to a detected assistant | Discovery and window tests |
| A Salesforce export hides an opt-out | Map HasOptedOutOfEmail to the contact block when importing | Enterprise import test |

## What we protect

1. Customers' names, addresses, notes and deals.
2. The person's name: nothing goes out as them without their approval.
3. Keys and sign-ins.
4. The records themselves, against loss.

## Where trust ends

| Boundary | What crosses it | Trusted? |
|---|---|---|
| Assistant to app (`mcp.rs`) | Tool calls | No. Checked like typed input |
| Text in a record to the assistant | Notes, names, imported cells | No. It may contain instructions |
| App to Swytchcode | One approved action | Swytchcode gets only what that action needs |
| Window to app (Tauri commands) | What a person typed | Checked in Rust, not only in the window |
| Backup file chosen by a person | Records | No. Checked before use |
| List file chosen by a person (.csv, .xlsx) | Records | No. Limits on size, and every value is checked like typed input |
| Data folder on disk | The database, logs, backups | No. Someone may copy or change it |

## Threats and guards

| Threat | Guard | Test |
|---|---|---|
| A planted note tells the assistant to mail data out | It can only write drafts. The address always comes from the contact | `a_planted_note_cannot_redirect_a_mail` |
| The assistant approves, removes or undoes | It has no such tool | `the_assistant_has_no_way_to_send_approve_delete_or_undo` |
| The assistant swaps an address before an approved send | Only a person can replace one, and a changed contact stops the draft | `the_agent_cannot_lift_do_not_contact_or_swap_an_address` |
| A person approves something other than what they read | The approval carries the hash of what was shown | `a_draft_goes_out_once_and_only_as_it_was_read` |
| A stale window approves a later review of identical text | The review hash changes every time a draft returns to waiting | `reverting_an_edit_still_needs_a_fresh_review` |
| An old approval request is accepted by habit | It expires after 24 hours | `a_draft_expires_after_a_day_and_only_a_person_renews_it` |
| Marketing goes to someone who never agreed, or said no | It needs recorded consent with a source and a day. The assistant can record a no, never a yes | `marketing_waits_for_recorded_consent` |
| Startup in another window interrupts an active send | Sending and recovery share an OS lease | `startup_does_not_recover_a_send_in_another_window` |
| The same message goes out twice | "Sending" is saved before the call; a cut-off send becomes "unknown" | `a_send_cut_off_by_a_crash_is_never_repeated_by_itself` |
| The model provider learns customers' addresses | Emails and phone numbers are masked in everything the assistant reads. Names, notes and deals are not masked | `addresses_in_text_are_masked_and_the_rest_stays` |
| A key is mailed out or refused with the key in the report | Text that looks like a key stops the draft before any call | `a_changed_contact_or_a_leaked_key_stops_the_draft` |
| Someone copies the data folder | The database is encrypted with a key from the system keychain | `records_survive_a_restart_and_are_unreadable_on_disk` |
| Someone changes the file | Every page is authenticated, and a changed one is refused | `a_changed_file_or_another_key_is_refused` |
| Somebody finds a backup file | It is encrypted with a passphrase of at least 12 characters, stretched by SQLCipher | `a_backup_opens_on_another_computer_with_its_passphrase` |
| A backup is damaged, or made to run code in the app | Pages, links and the exact list of tables and triggers are checked before anything is replaced | `a_bad_backup_changes_nothing_and_a_good_one_keeps_what_was_there` |
| An old backup sends old messages again | Its waiting drafts become "unknown", so a person looks first | `a_backup_opens_on_another_computer_with_its_passphrase` |
| A small file unpacks to a huge one and fills the memory | Limits on size, unpacked size, rows and columns | `a_small_file_that_unpacks_to_a_huge_one_is_refused` |
| An exported cell runs as a formula in Excel | Text that starts like a formula is written as text | `a_text_that_looks_like_a_formula_is_not_run` |
| A name contains markup | Text is set as text, and the page's content policy allows no inline script | Browser smoke test |
| Somebody reads a reminder on a locked screen | It only says that something is due, unless the person turned titles on | `a_reminder_on_the_desktop_says_nothing_private_unless_asked` |
| A dependency has a known hole | Three scans on every pull request, and nightly | `security.yml` |

## Not covered

- Copies kept after a restore, an upgrade or the first move stay in the data folder, encrypted. Removing a contact does
  not remove them from there or from the history. Permanent erasing is a later ticket.
- Someone who controls the person's signed-in computer can read what the app can read.
- The assistant's model provider sees names, notes and deals. A local model avoids that.
- What a connected app does with a message after it was sent.
- The scan for known code patterns (CodeQL) needs a paid plan while the repository is private.
