-- Links are checked when a change is complete, so its records can be written in any order.
CREATE TABLE business (
  id TEXT PRIMARY KEY CHECK (id = 'main'), name TEXT NOT NULL, template TEXT NOT NULL, currency TEXT NOT NULL
) STRICT;
CREATE TABLE pipelines (id TEXT PRIMARY KEY NOT NULL, name TEXT NOT NULL, position INTEGER NOT NULL) STRICT;
CREATE TABLE stages (
  id TEXT PRIMARY KEY NOT NULL,
  pipeline TEXT NOT NULL REFERENCES pipelines (id) DEFERRABLE INITIALLY DEFERRED,
  name TEXT NOT NULL,
  outcome TEXT NOT NULL CHECK (outcome IN ('open', 'won', 'lost')),
  position INTEGER NOT NULL,
  chance INTEGER,
  stale_days INTEGER
) STRICT;
CREATE INDEX stage_order ON stages (pipeline, position);
CREATE INDEX stage_outcome ON stages (outcome, id);

CREATE TABLE fields (
  id TEXT PRIMARY KEY NOT NULL, "on" TEXT NOT NULL, name TEXT NOT NULL, kind TEXT NOT NULL,
  options TEXT NOT NULL, position INTEGER NOT NULL, removed INTEGER NOT NULL
) STRICT;
-- The values in a record's `fields`, sorted. Filled by triggers; the record is the truth.
CREATE TABLE field_values (
  field TEXT NOT NULL, key ANY NOT NULL, record TEXT NOT NULL, PRIMARY KEY (field, key, record)
) STRICT, WITHOUT ROWID;
CREATE INDEX field_value_record ON field_values (record);

CREATE TABLE companies (
  n INTEGER PRIMARY KEY, id TEXT NOT NULL UNIQUE, name TEXT NOT NULL, domain TEXT NOT NULL, address TEXT NOT NULL,
  phone TEXT NOT NULL, country TEXT NOT NULL, tax_id TEXT NOT NULL, created TEXT NOT NULL
) STRICT;
CREATE INDEX company_name ON companies (fold(name), id);

CREATE TABLE contacts (
  n INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  name TEXT NOT NULL,
  email TEXT NOT NULL,
  more_emails TEXT NOT NULL,
  phone TEXT NOT NULL,
  more_phones TEXT NOT NULL,
  company_id TEXT REFERENCES companies (id) DEFERRABLE INITIALLY DEFERRED,
  legal TEXT NOT NULL,
  source TEXT NOT NULL,
  tags TEXT NOT NULL,
  do_not_contact INTEGER NOT NULL,
  consent TEXT NOT NULL,
  fields TEXT NOT NULL,
  created TEXT NOT NULL,
  updated TEXT NOT NULL
) STRICT;
CREATE INDEX contact_name ON contacts (fold(name), id);
CREATE INDEX contact_updated ON contacts (updated, id);
CREATE INDEX contact_company ON contacts (company_id);
-- Every address belongs to one contact, as the main one or as another. Filled by triggers.
CREATE TABLE addresses (email TEXT PRIMARY KEY NOT NULL, contact TEXT NOT NULL) STRICT, WITHOUT ROWID;
CREATE INDEX address_contact ON addresses (contact);

CREATE TABLE deals (
  n INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  title TEXT NOT NULL,
  contact_id TEXT NOT NULL REFERENCES contacts (id) DEFERRABLE INITIALLY DEFERRED,
  stage TEXT NOT NULL REFERENCES stages (id) DEFERRABLE INITIALLY DEFERRED,
  amount INTEGER,
  currency TEXT NOT NULL,
  fields TEXT NOT NULL,
  created TEXT NOT NULL,
  updated TEXT NOT NULL,
  stage_since TEXT NOT NULL
) STRICT;
CREATE INDEX deal_contact ON deals (contact_id, updated);
CREATE INDEX deal_stage ON deals (stage, updated, id);
CREATE INDEX deal_total ON deals (stage, currency, amount);
CREATE INDEX deal_updated ON deals (updated, id);
CREATE INDEX deal_title ON deals (fold(title), id);
CREATE INDEX deal_amount ON deals (coalesce(amount, -1), id);

CREATE TABLE tasks (
  n INTEGER PRIMARY KEY,
  id TEXT NOT NULL UNIQUE,
  title TEXT NOT NULL,
  due TEXT NOT NULL,
  done INTEGER NOT NULL,
  contact_id TEXT REFERENCES contacts (id) DEFERRABLE INITIALLY DEFERRED,
  deal_id TEXT REFERENCES deals (id) DEFERRABLE INITIALLY DEFERRED,
  created TEXT NOT NULL
) STRICT;
-- Tasks without a day come after the dated ones.
CREATE INDEX task_order ON tasks (done, due = '', due, created, id);
CREATE INDEX task_contact ON tasks (contact_id, done, due = '', due);
CREATE INDEX task_deal ON tasks (deal_id);

CREATE TABLE notes (
  id TEXT PRIMARY KEY NOT NULL,
  text TEXT NOT NULL,
  contact_id TEXT NOT NULL REFERENCES contacts (id) DEFERRABLE INITIALLY DEFERRED,
  deal_id TEXT REFERENCES deals (id) DEFERRABLE INITIALLY DEFERRED,
  created TEXT NOT NULL
) STRICT;
CREATE INDEX note_contact ON notes (contact_id, created, id);
CREATE INDEX note_deal ON notes (deal_id);

-- `at` is UTC, so activities from any time zone sort together.
CREATE TABLE activities (
  id TEXT PRIMARY KEY NOT NULL,
  kind TEXT NOT NULL CHECK (kind IN ('call', 'meeting')),
  title TEXT NOT NULL,
  text TEXT NOT NULL,
  at TEXT NOT NULL,
  minutes INTEGER,
  contact_id TEXT NOT NULL REFERENCES contacts (id) DEFERRABLE INITIALLY DEFERRED,
  deal_id TEXT REFERENCES deals (id) DEFERRABLE INITIALLY DEFERRED,
  created TEXT NOT NULL
) STRICT;
CREATE INDEX activity_contact ON activities (contact_id, at, id);
CREATE INDEX activity_deal ON activities (deal_id, at, id);

CREATE TABLE drafts (
  id TEXT PRIMARY KEY NOT NULL,
  contact_id TEXT NOT NULL REFERENCES contacts (id) DEFERRABLE INITIALLY DEFERRED,
  deal_id TEXT REFERENCES deals (id) DEFERRABLE INITIALLY DEFERRED,
  action TEXT NOT NULL,
  "by" TEXT NOT NULL,
  state TEXT NOT NULL,
  hash TEXT NOT NULL,
  note TEXT NOT NULL,
  created TEXT NOT NULL,
  updated TEXT NOT NULL
) STRICT;
CREATE INDEX draft_state ON drafts (state, created, id);
CREATE INDEX draft_created ON drafts (created, id);
CREATE INDEX draft_contact ON drafts (contact_id, updated, id);
CREATE INDEX draft_deal ON drafts (deal_id);

CREATE TABLE events (seq INTEGER PRIMARY KEY AUTOINCREMENT, at TEXT NOT NULL, "by" TEXT NOT NULL, what TEXT NOT NULL, undoes INTEGER) STRICT;
CREATE INDEX event_undo ON events (undoes) WHERE undoes IS NOT NULL;
CREATE TABLE changes (
  seq INTEGER NOT NULL REFERENCES events (seq),
  n INTEGER NOT NULL,
  kind TEXT NOT NULL,
  id TEXT NOT NULL,
  before TEXT,
  after TEXT,
  PRIMARY KEY (seq, n)
) STRICT, WITHOUT ROWID;
CREATE INDEX change_record ON changes (kind, id, seq);

-- Search. Marks count as letters, or a Hindi word would be cut at every vowel sign.
CREATE VIRTUAL TABLE contact_text USING fts5 (text, content = '', contentless_delete = 1, prefix = '2 3', tokenize = "unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'");
CREATE VIRTUAL TABLE deal_text USING fts5 (text, content = '', contentless_delete = 1, prefix = '2 3', tokenize = "unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'");
CREATE VIRTUAL TABLE task_text USING fts5 (text, content = '', contentless_delete = 1, prefix = '2 3', tokenize = "unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'");

CREATE VIEW contact_words AS SELECT c.n, concat_ws(' ', c.name, c.email, c.phone, digits(c.phone), k.name, c.source,
  (SELECT group_concat(value, ' ') FROM json_each(c.more_emails)), (SELECT group_concat(value || ' ' || digits(value), ' ') FROM json_each(c.more_phones)),
  (SELECT group_concat(value, ' ') FROM json_each(c.tags)), (SELECT group_concat(value, ' ') FROM json_each(c.fields))) AS text
  FROM contacts c LEFT JOIN companies k ON k.id = c.company_id;
CREATE VIEW deal_words AS SELECT d.n, concat_ws(' ', d.title, c.name, (SELECT group_concat(value, ' ') FROM json_each(d.fields))) AS text
  FROM deals d LEFT JOIN contacts c ON c.id = d.contact_id;

CREATE TRIGGER contact_added AFTER INSERT ON contacts BEGIN
  INSERT INTO contact_text (rowid, text) SELECT n, text FROM contact_words WHERE n = new.n;
  INSERT INTO field_values SELECT f.id, CASE f.kind WHEN 'number' THEN CAST(j.value AS REAL) ELSE fold(j.value) END, new.id FROM json_each(new.fields) j JOIN fields f ON f.id = j.key;
END;
CREATE TRIGGER contact_address_added AFTER INSERT ON contacts BEGIN
  INSERT INTO addresses SELECT new.email, new.id WHERE new.email <> '' UNION ALL SELECT value, new.id FROM json_each(new.more_emails);
END;
CREATE TRIGGER contact_address_changed AFTER UPDATE OF email, more_emails ON contacts WHEN old.email <> new.email OR old.more_emails <> new.more_emails BEGIN
  DELETE FROM addresses WHERE contact = new.id;
  INSERT INTO addresses SELECT new.email, new.id WHERE new.email <> '' UNION ALL SELECT value, new.id FROM json_each(new.more_emails);
END;
CREATE TRIGGER contact_address_removed AFTER DELETE ON contacts BEGIN DELETE FROM addresses WHERE contact = old.id; END;
CREATE TRIGGER contact_changed AFTER UPDATE OF name ON contacts BEGIN
  UPDATE contact_text SET text = (SELECT text FROM contact_words WHERE n = new.n) WHERE rowid = new.n;
END;
CREATE TRIGGER contact_renamed AFTER UPDATE OF name ON contacts WHEN old.name <> new.name BEGIN
  UPDATE deals SET title = title WHERE contact_id = new.id;
END;
CREATE TRIGGER contact_fields AFTER UPDATE OF fields ON contacts WHEN old.fields <> new.fields BEGIN
  DELETE FROM field_values WHERE record = new.id;
  INSERT INTO field_values SELECT f.id, CASE f.kind WHEN 'number' THEN CAST(j.value AS REAL) ELSE fold(j.value) END, new.id FROM json_each(new.fields) j JOIN fields f ON f.id = j.key;
END;
CREATE TRIGGER contact_removed AFTER DELETE ON contacts BEGIN
  DELETE FROM contact_text WHERE rowid = old.n;
  DELETE FROM field_values WHERE record = old.id;
END;
CREATE TRIGGER company_renamed AFTER UPDATE OF name ON companies WHEN old.name <> new.name BEGIN
  UPDATE contacts SET name = name WHERE company_id = new.id;
END;

CREATE TRIGGER deal_added AFTER INSERT ON deals BEGIN
  INSERT INTO deal_text (rowid, text) SELECT n, text FROM deal_words WHERE n = new.n;
  INSERT INTO field_values SELECT f.id, CASE f.kind WHEN 'number' THEN CAST(j.value AS REAL) ELSE fold(j.value) END, new.id FROM json_each(new.fields) j JOIN fields f ON f.id = j.key;
END;
CREATE TRIGGER deal_changed AFTER UPDATE OF title ON deals BEGIN
  UPDATE deal_text SET text = (SELECT text FROM deal_words WHERE n = new.n) WHERE rowid = new.n;
END;
CREATE TRIGGER deal_fields AFTER UPDATE OF fields ON deals WHEN old.fields <> new.fields BEGIN
  DELETE FROM field_values WHERE record = new.id;
  INSERT INTO field_values SELECT f.id, CASE f.kind WHEN 'number' THEN CAST(j.value AS REAL) ELSE fold(j.value) END, new.id FROM json_each(new.fields) j JOIN fields f ON f.id = j.key;
END;
CREATE TRIGGER deal_removed AFTER DELETE ON deals BEGIN
  DELETE FROM deal_text WHERE rowid = old.n;
  DELETE FROM field_values WHERE record = old.id;
END;

CREATE TRIGGER task_added AFTER INSERT ON tasks BEGIN INSERT INTO task_text (rowid, text) VALUES (new.n, new.title); END;
CREATE TRIGGER task_changed AFTER UPDATE OF title ON tasks WHEN old.title <> new.title BEGIN UPDATE task_text SET text = new.title WHERE rowid = new.n; END;
CREATE TRIGGER task_removed AFTER DELETE ON tasks BEGIN DELETE FROM task_text WHERE rowid = old.n; END;
