//! The Storage Manager's count and total size under each filter with no
//! search: the `storage_totals` table, which triggers keep from the releases'
//! storage rows, and the tests of that.

#[cfg(test)]
use super::*;

// The stored totals' count and size under the `stored` value `stored`, every
// release's with none.
#[cfg(test)]
coven::read!(
    StoredTotalsKept(stored: Option<i64>) { release_count: Option<u64>, total_size: Option<u64> },
    r#"
    SELECT SUM(held.release_count) AS release_count, SUM(held.total_size) AS total_size
    FROM @crate::fragments::StorageTotals AS held
    WHERE (:stored IS NULL OR held.stored = :stored)
"#
);

// How many releases each storage filter keeps, and their size: every release,
// those this device holds, and those only the cloud holds.
#[cfg(test)]
coven::read!(
    StoredTotalsAll { releases: u64, size: u64 },
    r#"
    SELECT COUNT(*) AS releases, COALESCE(SUM(kept.total_size), 0) AS size
    FROM @bae_records::release_storage::ReleaseStorage AS kept
"#
);

#[cfg(test)]
coven::read!(
    StoredTotalsLocal { releases: u64, size: u64 },
    r#"
    SELECT COUNT(*) AS releases, COALESCE(SUM(kept.total_size), 0) AS size
    FROM @bae_records::release_storage::ReleaseStorage AS kept
    WHERE kept.stored = 0
"#
);

#[cfg(test)]
coven::read!(
    StoredTotalsRemote { releases: u64, size: u64 },
    r#"
    SELECT COUNT(*) AS releases, COALESCE(SUM(kept.total_size), 0) AS size
    FROM @bae_records::release_storage::ReleaseStorage AS kept
    WHERE kept.stored = 1
"#
);

#[cfg(test)]
#[path = "storage_totals_tests.rs"]
mod tests;
