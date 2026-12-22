# Fix history

No released defects recorded. Assign the next F-number to each fix with trigger, cause, change, regression check and lesson.

- F-01 · Brand totals · same_label_separate_totals

## F-01
Switching brands could display the same total because contacts had workspace scope only. Add a nullable brand and count only the active scope. Preserve unassigned rows in the unassigned view. The two-brand regression failed on the old schema and checks counts 1, 1 and 2 after migration. Include brand scope in every contact aggregate.
