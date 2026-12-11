//! The apps' reads: each screen's SQL over the domains' fragments, with the
//! record the read generates for the app.

pub mod artist_list;
pub mod composer_list;
mod list_sort;
#[cfg(test)]
mod list_window_cost_tests;
pub mod person_text;
pub mod preferences;
pub mod recorded_storage;
pub mod release_details;
pub mod release_storage;
pub mod saving;
pub mod storage_queues;
pub mod work_rows;

/// The count `count` a `COUNT(*)` or a count column read.
fn count_of(count: i64) -> Result<u64, bae_store::DbError> {
    u64::try_from(count).map_err(|_error| bae_store::DbError::unreadable("a count", count))
}

#[cfg(test)]
mod tests {
    use bae_records::test_fixtures::bulk_library;
    use bae_store::Store;

    /// A library of 300 albums, each with an artist, a release and a work.
    pub(super) async fn library() -> (Store, bae_util::test_files::TestFolder) {
        let (db, tmp) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
        db.write(|sql| bulk_library::insert_on(&sql, 0, 300)).await.unwrap();
        (db, tmp)
    }
}
