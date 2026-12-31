-- The relay's database (spec/bae.md §12.8). An empty line ends each statement:
-- the release and the tests run them one by one. Times are seconds since 1970,
-- and a computer or a phone is the 64 hexadecimal digits of its key or id.
--
-- The phones that enrolled a key. `counter` is Apple's count of the key's
-- signatures. `requests` counts the phone's requests in `hour`, the number of
-- the hour since 1970 in which it made the last one.
CREATE TABLE IF NOT EXISTS phone (
  id TEXT PRIMARY KEY,
  platform TEXT NOT NULL CHECK (platform IN ('apple', 'android')),
  key TEXT NOT NULL,
  counter INTEGER NOT NULL,
  revoked INTEGER NOT NULL CHECK (revoked IN (0, 1)),
  hour INTEGER NOT NULL,
  requests INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- The certificates of the Android phones' chains, by their serial numbers.
CREATE TABLE IF NOT EXISTS certificate (
  serial TEXT NOT NULL,
  phone TEXT NOT NULL REFERENCES phone (id) ON DELETE CASCADE,
  PRIMARY KEY (serial, phone)
) STRICT, WITHOUT ROWID;

CREATE INDEX IF NOT EXISTS certificate_phone ON certificate (phone);

-- Which phone vouches for which computer, until when. This row alone decides
-- whether a vouch is valid.
CREATE TABLE IF NOT EXISTS vouch (
  phone TEXT NOT NULL REFERENCES phone (id),
  computer TEXT NOT NULL,
  vouched_at INTEGER NOT NULL,
  ends INTEGER NOT NULL,
  agreement_ended INTEGER NOT NULL CHECK (agreement_ended IN (0, 1)),
  PRIMARY KEY (phone, computer)
) STRICT, WITHOUT ROWID;

CREATE INDEX IF NOT EXISTS vouch_computer ON vouch (computer, ends);

-- The computers that the relay's owner blocked.
CREATE TABLE IF NOT EXISTS block (
  computer TEXT PRIMARY KEY,
  since INTEGER NOT NULL
) STRICT, WITHOUT ROWID;

-- The computers whose object has yet to read a change of the rows above. The
-- triggers add a row with each change, and the Worker removes it once the
-- object has read the rows after it.
CREATE TABLE IF NOT EXISTS untold (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  computer TEXT NOT NULL
) STRICT;

CREATE INDEX IF NOT EXISTS untold_computer ON untold (computer);

CREATE TRIGGER IF NOT EXISTS vouch_added AFTER INSERT ON vouch BEGIN
  INSERT INTO untold (computer) VALUES (NEW.computer);
END;

CREATE TRIGGER IF NOT EXISTS vouch_changed AFTER UPDATE OF ends ON vouch BEGIN
  INSERT INTO untold (computer) VALUES (NEW.computer);
END;

CREATE TRIGGER IF NOT EXISTS block_added AFTER INSERT ON block BEGIN
  INSERT INTO untold (computer) VALUES (NEW.computer);
END;

CREATE TRIGGER IF NOT EXISTS block_removed AFTER DELETE ON block BEGIN
  INSERT INTO untold (computer) VALUES (OLD.computer);
END;

-- What each computer's devices used on each day (UTC, as YYYY-MM-DD).
CREATE TABLE IF NOT EXISTS computer_day (
  computer TEXT NOT NULL,
  day TEXT NOT NULL,
  most_open INTEGER NOT NULL,
  opened INTEGER NOT NULL,
  to_computer INTEGER NOT NULL,
  to_devices INTEGER NOT NULL,
  PRIMARY KEY (computer, day)
) STRICT, WITHOUT ROWID;

CREATE INDEX IF NOT EXISTS computer_day_day ON computer_day (day);

-- The last good copy of what Google publishes: the keys of its roots and the
-- serial numbers of the certificates it revoked, each a JSON list.
CREATE TABLE IF NOT EXISTS google (
  one INTEGER PRIMARY KEY CHECK (one = 1),
  fetched_at INTEGER NOT NULL,
  roots TEXT NOT NULL,
  revoked TEXT NOT NULL
) STRICT;
