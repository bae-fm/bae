use crate::{DbError, Store};
use coven::ClockRef;

impl Store {
    /// This store with `clock` stamping its writes, for a test whose later
    /// writes happen at another time than its first.
    pub fn under_clock_for_test(&self, clock: ClockRef) -> Self {
        Self::new(self.inner.handle.clone(), clock, self.inner.bugs.clone())
    }

    /// Lower the most parameters one statement of this store can bind to
    /// `parameters`, so a test of a list longer than that passes a few dozen
    /// ids, not more than SQLite's limit. Install it after the test's seeding
    /// and before the read it checks.
    pub async fn limit_bound_parameters_for_test(&self, parameters: i32) -> Result<(), DbError> {
        self.inner.handle.test_limit_bound_parameters(parameters).await.map_err(DbError::from)
    }

    /// Count the work this store's connections run from here on into the
    /// counter returned: what a test of a write's or a read's cost measures.
    pub async fn track_work_for_test(&self) -> Result<coven::WorkCounter, DbError> {
        let counter = coven::WorkCounter::new();
        self.inner.handle.test_track_work(counter.clone()).await.map_err(DbError::from)?;
        Ok(counter)
    }

    /// What each statement of `reads` takes and returns on this store, or why
    /// it did not run: what the test of how a read's work grows measures.
    /// `value` gives what a read's parameter binds, or none where the test has
    /// no value for it. A statement stops once it takes `stop_after` steps, and
    /// says so.
    pub async fn run_reads_for_test(
        &self,
        reads: &[coven::growth::DeclaredRead],
        stop_after: usize,
        value: impl Fn(
            &coven::growth::DeclaredRead,
            &coven::growth::DeclaredParameter,
        ) -> Option<coven::types::Value>,
    ) -> Result<
        std::collections::BTreeMap<
            coven::growth::StatementName,
            Result<coven::growth::Ran, String>,
        >,
        DbError,
    > {
        coven::run_reads(&self.inner.handle, reads, stop_after, value).await.map_err(DbError::from)
    }

    /// What each of `writes` that `saves` runs on this store takes and changes:
    /// what the test of how a write's work grows measures.
    pub async fn run_writes_for_test(
        &self,
        writes: &[coven::growth::DeclaredWrite],
        saves: impl std::future::Future<Output = ()>,
    ) -> Result<
        std::collections::BTreeMap<
            coven::growth::StatementName,
            Result<coven::growth::Ran, String>,
        >,
        DbError,
    > {
        coven::run_writes(&self.inner.handle, writes, saves).await.map_err(DbError::from)
    }

    /// Record the statements this store's reads and live queries run from
    /// here on, in order with their bound values written in, until the log
    /// returned drops. The log does not record writes, nor coven's own reads
    /// of its `_coven_` tables, which run on the same connections as it
    /// starts up and in the background.
    pub async fn record_statements_for_test(&self) -> Result<LibraryStatements, DbError> {
        let log = coven::StatementLog::new();
        self.inner.handle.test_record_statements(log.clone()).await.map_err(DbError::from)?;
        Ok(LibraryStatements(log))
    }

    pub fn store_id_for_test(&self) -> coven::StoreId {
        self.store_id()
    }

    /// Every row each write still waiting to upload records, oldest write
    /// first: a row it changes as its table's name, and a row its SQL touched
    /// with no net change as `"<table> (unchanged)"`. Sorted within a write.
    pub async fn queued_write_rows_for_test(&self) -> Result<Vec<Vec<String>>, DbError> {
        Ok(self
            .inner
            .handle
            .test_queued_writes()
            .await?
            .into_iter()
            .map(|write| {
                let mut tables: Vec<String> = write
                    .parts
                    .iter()
                    .flat_map(|part| {
                        part.rows.iter().map(|change| change.row.table.clone()).chain(
                            part.executions
                                .iter()
                                .map(|row| format!("{} (unchanged)", row.row.table)),
                        )
                    })
                    .collect();
                tables.sort();
                tables
            })
            .collect())
    }

    /// How many writes this device committed and has not yet sent to storage.
    pub async fn unsent_writes_for_test(&self) -> Result<u64, DbError> {
        Ok(self.inner.handle.unsent_work().await.map_err(DbError::from)?.writes)
    }

    /// Wait until each write that this device committed is in storage.
    pub async fn until_sent_for_test(&self) {
        let mut unsent = self.inner.handle.subscribe_unsent_work();
        while unsent
            .next_inline()
            .await
            .expect("the live query goes on")
            .expect("read the unsent work")
            .writes
            > 0
        {}
    }

    /// How many files wait in this device's upload queue.
    pub async fn queued_upload_count_for_test(&self) -> Result<i64, DbError> {
        self.read(|sql| {
            Ok(sql
                .sql
                .query_row("SELECT COUNT(*) FROM coven_upload_queue", [], |row| row.get(0))?)
        })
        .await
    }

    /// How many of the files waiting in this device's upload queue are in
    /// `namespace`.
    pub async fn queued_upload_count_in_namespace_for_test(
        &self,
        namespace: &str,
    ) -> Result<i64, DbError> {
        let namespace = namespace.to_string();
        self.read(move |sql| {
            Ok(sql.sql.query_row(
                "SELECT COUNT(*) FROM coven_uploads AS upload \
                 JOIN coven_files AS f ON f.id = upload.file WHERE f.namespace = ?1",
                [namespace],
                |row| row.get(0),
            )?)
        })
        .await
    }
}

/// The statements a store's reads and live queries ran that read the library.
pub struct LibraryStatements(coven::StatementLog);

impl LibraryStatements {
    /// The statements recorded since the last take, in order.
    pub fn take(&self) -> Vec<String> {
        self.0.take().into_iter().filter(|statement| !statement.contains("_coven_")).collect()
    }
}
