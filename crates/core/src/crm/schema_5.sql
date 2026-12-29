-- When in the day, what sort of work, how much it matters, more words, and how it comes back.
-- `first` is the day a repeating task began: the 31st stays the 31st after a short month.
ALTER TABLE tasks ADD COLUMN time TEXT NOT NULL DEFAULT '';
ALTER TABLE tasks ADD COLUMN kind TEXT NOT NULL DEFAULT '';
ALTER TABLE tasks ADD COLUMN important INTEGER NOT NULL DEFAULT 0;
ALTER TABLE tasks ADD COLUMN note TEXT NOT NULL DEFAULT '';
ALTER TABLE tasks ADD COLUMN repeats TEXT NOT NULL DEFAULT '';
ALTER TABLE tasks ADD COLUMN first TEXT NOT NULL DEFAULT '';
DROP INDEX task_order;
CREATE INDEX task_order ON tasks (done, due = '', due, important DESC, time = '', time, created, id);
-- The calendar.
CREATE INDEX activity_at ON activities (at, id);
CREATE INDEX draft_starts ON drafts (strftime('%Y-%m-%dT%H:%M:%SZ', action ->> 'starts')) WHERE action ->> 'kind' = 'meeting';
-- What the person was told about. `at` is the moment it was for, so a task that moves is told again.
-- This is no change to a record, so it has no history.
CREATE TABLE notices (
  kind TEXT NOT NULL,
  id TEXT NOT NULL,
  at TEXT NOT NULL,
  told TEXT NOT NULL,
  seen INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (kind, id, at)
) STRICT, WITHOUT ROWID;
CREATE INDEX notice_told ON notices (told);
