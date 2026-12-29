-- The day a deal is expected to close, and why one was lost.
ALTER TABLE deals ADD COLUMN closes TEXT NOT NULL DEFAULT '';
ALTER TABLE deals ADD COLUMN lost_reason TEXT NOT NULL DEFAULT '';
-- Deals without a day come after the dated ones.
CREATE INDEX deal_closes ON deals (iif(closes = '', '9999', closes), id);
DROP INDEX task_deal;
CREATE INDEX task_deal ON tasks (deal_id, done, due = '', due);
