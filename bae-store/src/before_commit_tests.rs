use std::sync::atomic::{AtomicUsize, Ordering};

use crate::{Schema, SchemaPart};

static RUNS: AtomicUsize = AtomicUsize::new(0);

fn count_run(_: &crate::CommitContext<'_>) -> Result<(), coven::DbError> {
    RUNS.fetch_add(1, Ordering::SeqCst);
    Ok(())
}

const PARTS: &[SchemaPart] =
    &[SchemaPart::new(&["CREATE TABLE IF NOT EXISTS followed_rows (id INTEGER PRIMARY KEY);
     CREATE TABLE IF NOT EXISTS other_rows (id INTEGER PRIMARY KEY);"])
    .before_commit(count_run, &["followed_rows"])];

/// A function runs in a transaction whose statements may write a table it
/// follows, and in no other.
#[tokio::test]
async fn a_function_runs_only_when_a_table_it_follows_may_be_written() {
    let (db, _tmp) = crate::test_fixtures::temp_db(Schema::new(&[PARTS])).await;
    let before = RUNS.load(Ordering::SeqCst);

    db.call(|sql| Ok(sql.sql.execute("INSERT INTO other_rows (id) VALUES (1)", [])?))
        .await
        .unwrap();
    assert_eq!(RUNS.load(Ordering::SeqCst), before, "a write of another table ran the function");

    db.call(|sql| Ok(sql.sql.execute("INSERT INTO followed_rows (id) VALUES (1)", [])?))
        .await
        .unwrap();
    assert_eq!(RUNS.load(Ordering::SeqCst), before + 1);
    db.close().await.unwrap();
}
