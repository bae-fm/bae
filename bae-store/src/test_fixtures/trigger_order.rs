//! What only SQL shows of the app's triggers, for the tests that hold a
//! result right whichever of several triggers on one event SQLite runs first,
//! and that count how often writes ask a view's INSTEAD OF trigger to run.
//! SQLite promises no order among the triggers on one event; in practice it
//! runs the newest first. Each instrument is a test part of the crate that
//! owns what it watches, which a test adds to its schema (`Schema::followed_by`,
//! `Schema::trigger_first`), and the reads of what it recorded are reads of
//! the store.

use crate::Store;

/// The table, of those a watching test part's triggers note into
/// `watched_insert`, that the store's writes inserted a row into first, if
/// they inserted into any; the watch then starts again.
pub async fn first_insert(store: &Store) -> Option<String> {
    store
        .call(|sql| {
            let first = sql
                .sql
                .query("SELECT step FROM watched_insert ORDER BY id LIMIT 1", [], |row| {
                    row.get::<_, String>(0)
                })?
                .into_iter()
                .next();
            sql.sql.execute("DELETE FROM watched_insert", [])?;
            Ok(first)
        })
        .await
        .unwrap()
}

/// How many times the store's writes asked a view to refresh each key, as
/// a test part counts them in `<view>_counted`.
pub struct RefreshCount {
    table: String,
}

impl RefreshCount {
    /// The count a test part keeps for the view `view`.
    pub fn of_view(view: &str) -> Self {
        Self { table: format!("{view}_counted") }
    }

    /// How many refreshes of `key` writes asked for since the count began or
    /// was last cleared.
    pub async fn of(&self, store: &Store, key: &str) -> i64 {
        let (statement, key) =
            (format!("SELECT count(*) FROM {} WHERE key = ?1", self.table), key.to_string());
        store
            .read(move |sql| Ok(sql.sql.query_row(&statement, [&key], |row| row.get(0))?))
            .await
            .unwrap()
    }

    /// Start the count again from nothing.
    pub async fn clear(&self, store: &Store) {
        let statement = format!("DELETE FROM {}", self.table);
        store.call(move |sql| Ok(sql.sql.execute(&statement, [])?)).await.unwrap();
    }
}
