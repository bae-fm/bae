//! Test stores on a schema and the rows tests seed them with, for the tests of
//! this crate and every crate that builds on it.

/// The schema of a store with no part, for a test of the store itself.
#[cfg(test)]
pub(crate) static NO_PARTS: &crate::Schema = {
    static SCHEMA: crate::Schema = crate::Schema::new(&[]);
    &SCHEMA
};

/// A store on `schema` in a fresh temp directory, under the real clock.
/// The `TestFolder` owns the file, so it must outlive the handle.
pub async fn temp_db(
    schema: &'static crate::Schema,
) -> (crate::Store, bae_util::test_files::TestFolder) {
    let tmp = bae_util::test_files::TestFolder::new();
    let db =
        crate::Store::new_test(schema, tmp.path(), std::sync::Arc::new(coven::SystemClock)).await;
    (db, tmp)
}

/// `temp_db`, whose commits wait for no sync to disk, for a test that fills a
/// large library through the domains' writes, one commit at a time, and cuts
/// no power. A power loss can damage such a store, so a test of what survives a
/// crash, or a measurement of how long a write takes, takes `temp_db`.
pub async fn temp_db_unsynced(
    schema: &'static crate::Schema,
) -> (crate::Store, bae_util::test_files::TestFolder) {
    let tmp = bae_util::test_files::TestFolder::new();
    let sources = crate::TestSources::system();
    let (_, handle) = kept_store::blank_store_in(schema, tmp.path(), &sources, |builder| {
        builder.unsynced_commits()
    })
    .await;
    (sources.store(handle), tmp)
}

/// `temp_db`, with the bugs its calls carry back heard by the sink it returns,
/// for a test that takes them.
pub async fn temp_db_hearing_bugs(
    schema: &'static crate::Schema,
) -> (crate::Store, bae_util::test_files::TestFolder, std::sync::Arc<coven::task::HeardBugs>) {
    let tmp = bae_util::test_files::TestFolder::new();
    let heard = coven::task::HeardBugs::shared();
    let db = crate::Store::new_test_reporting_to(
        schema,
        tmp.path(),
        std::sync::Arc::new(coven::SystemClock),
        heard.clone(),
    )
    .await;
    (db, tmp, heard)
}

/// The instant the import fixtures pin their clock to.
pub fn fixed_now() -> time::UtcDateTime {
    bae_util::timestamp::parse_rfc3339("2026-01-15T12:00:00Z").unwrap()
}

/// `temp_db` under that pinned clock instead of the system one.
pub async fn empty_db(
    schema: &'static crate::Schema,
) -> (crate::Store, bae_util::test_files::TestFolder) {
    let tmp = bae_util::test_files::TestFolder::new();
    let db = crate::Store::new_test(
        schema,
        tmp.path(),
        std::sync::Arc::new(coven::FixedClock::new((fixed_now()).into())),
    )
    .await;
    (db, tmp)
}

pub mod bare_statements;
pub mod kept_store;
pub mod list_checks;
pub mod live_query;
pub mod measurement_program;
pub mod planted_damage;
pub mod query_plan;
pub mod schema_checks;
pub mod trigger_order;
pub mod window_cost;
