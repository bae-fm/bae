-- coven keeps this table's rows in this process's memory, and no migration
-- makes it. coven checks none of its constraints on the rows bae puts: they
-- state what the rows always hold.

-- No device can connect to this computer, which keeps the library: bae does
-- not listen for devices, such as while another app uses the port, or the
-- system's firewall lets none of them through to bae. Its one row is there
-- while that holds. The sync status shows it where sync has no problem of its
-- own.
CREATE TABLE sync_unreachable (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1)
) STRICT;
