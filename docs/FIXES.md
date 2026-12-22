# Fix history

No released defects recorded. Assign the next F-number to each fix with trigger, cause, change, regression check and lesson.

- F-02 · Expired reviews · expired_review_requires_new_version
- F-01 · Brand totals · same_label_separate_totals

## F-01
Switching brands could display the same total because contacts had workspace scope only. Add a nullable brand and count only the active scope. Preserve unassigned rows in the unassigned view. The two-brand regression failed on the old schema and checks counts 1, 1 and 2 after migration. Include brand scope in every contact aggregate.

## F-02
After 24 hours an old decision looked undecided. The immutable record correctly blocked reuse, leaving the displayed buttons unusable. Distinguish expired decisions, hide those buttons and request a fresh version. The regression expired_review_requires_new_version failed before this change. Preserve the distinction between absent and expired evidence.
