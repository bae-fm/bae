-- The full disk's host table: coven keeps its row in this process's memory,
-- and no migration makes it.

-- The causes of the first write that a full disk stopped with nobody waiting
-- for it, such as a scan's or the download queue's. Put as that write fails,
-- and kept until the library closes: on a nearly full disk small writes
-- succeed between large ones that fail, so no later success removes it. The
-- Activity panel lists it under Needs attention. The process keeps it, so it
-- goes with the process, and it never syncs. coven checks none of the table's
-- constraints on the row bae puts: they state what the row always holds.
CREATE TABLE full_disk (
    singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
    detail TEXT NOT NULL
) STRICT;
