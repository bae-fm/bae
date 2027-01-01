-- coven keeps this table's rows in this process's memory, and no migration
-- makes it. coven checks none of its constraints on the rows bae puts: they
-- state what the rows always hold.

-- The system refuses bae the local network, so this device cannot look for the
-- computer that keeps the library there. Its one row is there from a search
-- that the system refused until one that it let run.
CREATE TABLE sync_local_network_refused (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1)
) STRICT;
