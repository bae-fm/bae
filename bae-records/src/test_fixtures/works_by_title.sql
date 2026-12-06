-- A breaking change to the records' schema, as an update of the app brings
-- one: an index on a synced table.
CREATE INDEX works_by_title ON works(title);
