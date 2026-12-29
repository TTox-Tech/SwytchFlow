-- What this person does at their company.
ALTER TABLE contacts ADD COLUMN role TEXT NOT NULL DEFAULT '';
DROP VIEW contact_words;
CREATE VIEW contact_words AS SELECT c.n, concat_ws(' ', c.name, c.email, c.phone, digits(c.phone), k.name, c.role, c.source,
  (SELECT group_concat(value, ' ') FROM json_each(c.more_emails)), (SELECT group_concat(value || ' ' || digits(value), ' ') FROM json_each(c.more_phones)),
  (SELECT group_concat(value, ' ') FROM json_each(c.tags)), (SELECT group_concat(value, ' ') FROM json_each(c.fields))) AS text
  FROM contacts c LEFT JOIN companies k ON k.id = c.company_id;
-- The last ten digits: the same number with and without its country code.
CREATE INDEX contact_phone ON contacts (substr(digits(phone), -10), id);

CREATE VIRTUAL TABLE company_text USING fts5 (text, content = '', contentless_delete = 1, prefix = '2 3', tokenize = "unicode61 remove_diacritics 2 categories 'L* N* Co Mn Mc'");
CREATE VIEW company_words AS SELECT n, concat_ws(' ', name, domain, phone, digits(phone), address, country, tax_id) AS text FROM companies;
INSERT INTO company_text (rowid, text) SELECT n, text FROM company_words;
CREATE TRIGGER company_added AFTER INSERT ON companies BEGIN
  INSERT INTO company_text (rowid, text) SELECT n, text FROM company_words WHERE n = new.n;
END;
CREATE TRIGGER company_changed AFTER UPDATE OF name ON companies BEGIN
  UPDATE company_text SET text = (SELECT text FROM company_words WHERE n = new.n) WHERE rowid = new.n;
END;
CREATE TRIGGER company_removed AFTER DELETE ON companies BEGIN DELETE FROM company_text WHERE rowid = old.n; END;

-- People on a deal besides the contact it belongs to.
CREATE TABLE deal_people (
  id TEXT PRIMARY KEY NOT NULL,
  deal_id TEXT NOT NULL REFERENCES deals (id) DEFERRABLE INITIALLY DEFERRED,
  contact_id TEXT NOT NULL REFERENCES contacts (id) DEFERRABLE INITIALLY DEFERRED,
  role TEXT NOT NULL,
  UNIQUE (deal_id, contact_id)
) STRICT;
CREATE INDEX deal_person ON deal_people (contact_id);

CREATE TABLE views (
  id TEXT PRIMARY KEY NOT NULL, "on" TEXT NOT NULL, name TEXT NOT NULL, look TEXT NOT NULL, pinned INTEGER NOT NULL, created TEXT NOT NULL
) STRICT;
