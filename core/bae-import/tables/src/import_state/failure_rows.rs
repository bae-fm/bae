//! Persisted terminal import failures.
//! Its table is `failure_rows.sql`, which every device's library holds.

use super::*;
use bae_diagnostics::{category_column, category_of, UiError};
use bae_import_base::ImportFailure;
use bae_store::WriteStatements as _;
use bae_util::timestamp::StoredTimestamp as _;

#[cfg(any(test, feature = "test-utils", debug_assertions))]
coven::read!(
    StoredFailure(content_hash: String),
    r#"
    SELECT failure.error, failure.category, failure.failed_at
    FROM import_candidate_failure AS failure
    WHERE failure.content_hash = :content_hash
"#
);

coven::read!(
    CandidateEditRevision(content_hash: String) { edit_revision: i64 },
    r#"
    SELECT state.edit_revision
    FROM @crate::import_state::candidate_rows::StoredCandidateRevisions AS state
    WHERE state.content_hash = :content_hash
"#
);

/// The failure the last import of `candidate` left.
#[cfg(any(test, feature = "test-utils", debug_assertions))]
pub(super) fn load_failure_on(
    sql: &ReadContext<'_>,
    content_hash: &str,
) -> Result<Option<ImportFailure>, DbError> {
    bae_store::statement_optional(
        sql,
        &StoredFailureParams { content_hash: content_hash.to_owned() },
    )?
    .map(|failure| failure_of(failure.error, &failure.category, &failure.failed_at))
    .transpose()
}

/// The failure that the columns `error`, `category` and `failed_at` of
/// `import_candidate_failure` hold.
pub fn failure_of(
    error: String,
    category: &str,
    failed_at: &str,
) -> Result<ImportFailure, DbError> {
    Ok(ImportFailure {
        error: error_of(error, category, "import_candidate_failure.category")?,
        failed_at: bae_util::timestamp::parse_rfc3339(failed_at).map_err(|parse_error| {
            DbError::unreadable(
                "import_candidate_failure.failed_at",
                format!("{failed_at}: {parse_error}"),
            )
        })?,
    })
}

/// Why something failed, as a text column and a category column hold it,
/// such as `error` and `category` of `import_candidate_failure`.
/// `column` names the category's column, for a value nothing here writes.
pub fn error_of(error: String, category: &str, column: &'static str) -> Result<UiError, DbError> {
    let category = category_of(category).map_err(|unread| DbError::unreadable(column, unread))?;
    Ok(UiError::diagnostic(category, error))
}

coven::write!(
    DeleteImportFailure(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_failure WHERE content_hash = :content_hash
"#
);

coven::write!(
    UpsertImportFailure(content_hash: &'p str, error: &'p str, category: String, failed_at: String),
    r#"
    INSERT INTO import_candidate_failure (content_hash, error, category, failed_at)
    VALUES (:content_hash, :error, :category, :failed_at)
    ON CONFLICT (content_hash) DO UPDATE SET
        error = excluded.error, category = excluded.category, failed_at = excluded.failed_at
"#
);

/// Drop the failure the last import of `content_hash` left.
pub(crate) fn delete_failure_on(sql: &WriteContext<'_>, content_hash: &str) -> Result<(), DbError> {
    sql.run(&DeleteImportFailureParams { content_hash })?;
    Ok(())
}

/// What the write that ends a failed import did.
#[derive(Debug)]
pub enum FailedImportEnd {
    /// The failure is the candidate's.
    Recorded,
    /// The candidate changed meanwhile, so the import ended with no failure to
    /// record on it.
    CandidateChanged(CandidateStateRefusal),
    /// The import did not own the candidate: a person cancelled it, which
    /// ended it.
    NotOwner,
}

/// Record that an import of `content_hash` at `edit_revision` failed, inside
/// the caller's write, unless the candidate changed, which writes nothing and
/// is the refusal returned.
fn save_failure_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
    edit_revision: u64,
    failure: &ImportFailure,
) -> Result<Result<(), CandidateStateRefusal>, DbError> {
    let Some(stored) = bae_store::statement_optional(
        sql,
        &CandidateEditRevisionParams { content_hash: content_hash.to_owned() },
    )?
    else {
        return Ok(Err(CandidateStateRefusal::NoState(content_hash.to_string())));
    };
    if stored.edit_revision != to_i64(edit_revision, "candidate edit revision")? {
        return Ok(Err(CandidateStateRefusal::FilesChanged {
            content_hash: content_hash.to_string(),
            revision: edit_revision,
        }));
    }
    let failed_at = failure.failed_at.to_rfc3339();
    let UiError::Diagnostic { category, detail, fields: _ } = &failure.error;
    sql.run(&UpsertImportFailureParams {
        content_hash,
        error: detail,
        category: category_column(category.clone()),
        failed_at,
    })?;
    Ok(Ok(()))
}

impl ImportTables {
    /// The failure the last import of the candidate `content_hash` left,
    /// read apart from the candidate's other rows, which a test may damage.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn load_import_failure(
        &self,
        content_hash: &str,
    ) -> Result<Option<ImportFailure>, DbError> {
        let content_hash = content_hash.to_string();
        self.store.read(move |sql| load_failure_on(&sql, &content_hash)).await
    }

    /// Record that an import of this candidate failed, so the pane still
    /// offers Retry after a relaunch.
    pub async fn save_import_candidate_failure(
        &self,
        content_hash: &str,
        edit_revision: u64,
        failure: &ImportFailure,
    ) -> Result<(), bae_import_base::ImportError> {
        let content_hash = content_hash.to_string();
        let failure = failure.clone();
        self.store
            .write(move |sql| Ok(save_failure_on(&sql, &content_hash, edit_revision, &failure)??))
            .await
    }

    /// Record that the import `import_id` of the candidate at
    /// `candidate_key` failed, and end its claim on the candidate, in one
    /// write: no read sees the import ended without its failure, or the
    /// failure beside the import still going.
    pub async fn fail_candidate_import(
        &self,
        content_hash: &str,
        edit_revision: u64,
        failure: &ImportFailure,
        candidate_key: &bae_import_base::CandidateKey,
        import_id: &str,
    ) -> Result<FailedImportEnd, DbError> {
        let content_hash = content_hash.to_string();
        let failure = failure.clone();
        let candidate_key = candidate_key.clone();
        let import_id = import_id.to_string();
        self.store
            .call(move |sql| {
                if !super::move_import_on(sql, &candidate_key, &import_id, None)? {
                    return Ok(FailedImportEnd::NotOwner);
                }
                Ok(match save_failure_on(sql, &content_hash, edit_revision, &failure)? {
                    Ok(()) => FailedImportEnd::Recorded,
                    Err(refusal) => FailedImportEnd::CandidateChanged(refusal),
                })
            })
            .await
    }
}

#[cfg(test)]
#[path = "failure_rows_tests.rs"]
pub mod tests;
