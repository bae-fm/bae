-- coven keeps this table's rows in this process's memory, and no migration
-- makes it. coven checks none of its constraints on the rows bae puts: they
-- state what the rows always hold.

-- Whether the person turned bae's relay on for the library that this computer
-- keeps. Its one row is there while this computer keeps the library and this
-- build of bae has a relay.
CREATE TABLE sync_relay (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    turned_on INTEGER NOT NULL CHECK (turned_on IN (0, 1))
) STRICT;
