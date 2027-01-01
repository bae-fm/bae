-- The unavailable originals' host table: coven keeps its rows in this
-- process's memory, and no migration makes it.

-- Each coven file of this computer, which keeps the library, whose original
-- coven last found that it can't read, with what is wrong with the original:
-- 'Missing', 'Changed', 'PermissionDenied' or 'Unreadable'. Empty on a device
-- that doesn't keep the library. coven finds the problems again as the
-- library opens, so the rows go with the process, and they never sync. coven
-- checks none of the table's constraints on a row bae puts: they state what
-- a row always holds.
CREATE TABLE unavailable_original (
    file TEXT PRIMARY KEY,
    problem TEXT NOT NULL
        CHECK (problem IN ('Missing', 'Changed', 'PermissionDenied', 'Unreadable'))
) STRICT;
