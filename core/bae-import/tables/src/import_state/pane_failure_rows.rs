//! The import pane's last command for a candidate, when it failed: which
//! command, and why. Its table is `pane_failure_rows.sql`, which every
//! device's library holds.

use super::*;
use bae_diagnostics::{category_column, category_of, UiError};
use bae_import_base::PaneCommand;
use bae_import_base::PaneFailure;
use bae_store::WriteStatements as _;

fn command_column(command: PaneCommand) -> &'static str {
    match command {
        PaneCommand::Import => "import",
        PaneCommand::ReadFileTags => "read_file_tags",
        PaneCommand::ChangeLookups => "change_lookups",
        PaneCommand::ChangeSearchWords => "change_search_words",
        PaneCommand::ChangeAgreements => "change_agreements",
        PaneCommand::KeepOwnDraft => "keep_own_draft",
        PaneCommand::LinkSharedAlbum => "link_shared_album",
        PaneCommand::Unlink => "unlink",
    }
}

fn command_of(column: &str) -> Result<PaneCommand, DbError> {
    Ok(match column {
        "import" => PaneCommand::Import,
        "read_file_tags" => PaneCommand::ReadFileTags,
        "change_lookups" => PaneCommand::ChangeLookups,
        "change_search_words" => PaneCommand::ChangeSearchWords,
        "change_agreements" => PaneCommand::ChangeAgreements,
        "keep_own_draft" => PaneCommand::KeepOwnDraft,
        "link_shared_album" => PaneCommand::LinkSharedAlbum,
        "unlink" => PaneCommand::Unlink,
        other => return Err(DbError::unreadable("import_candidate_pane_failure.command", other)),
    })
}

#[cfg(any(test, feature = "test-utils", debug_assertions))]
coven::read!(
    StoredPaneFailure(content_hash: String),
    r#"
    SELECT failure.command, failure.category, failure.detail
    FROM import_candidate_pane_failure AS failure
    WHERE failure.content_hash = :content_hash
"#
);

#[cfg(any(test, feature = "test-utils", debug_assertions))]
/// The failure the pane states for `candidate`'s last command, or `None`
/// when that command did not fail.
pub(super) fn load_pane_failure_on(
    sql: &ReadContext<'_>,
    content_hash: &str,
) -> Result<Option<PaneFailure>, DbError> {
    let stored = StoredPaneFailureParams { content_hash: content_hash.to_owned() };
    bae_store::statement_optional(sql, &stored)?
        .map(|failure| pane_failure_of(&failure.command, &failure.category, failure.detail))
        .transpose()
}

/// The failure of the pane's last command that the columns `command`,
/// `category` and `detail` of `import_candidate_pane_failure` hold.
pub fn pane_failure_of(
    command: &str,
    category: &str,
    detail: String,
) -> Result<PaneFailure, DbError> {
    let category = category_of(category)
        .map_err(|unread| DbError::unreadable("import_candidate_pane_failure.category", unread))?;
    Ok(PaneFailure { command: command_of(command)?, error: UiError::diagnostic(category, detail) })
}

coven::write!(
    DeletePaneFailure(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_pane_failure WHERE content_hash = :content_hash
"#
);

coven::write!(
    UpsertPaneFailure(
        content_hash: &'p str,
        command: &'static str,
        category: String,
        detail: String,
    ),
    r#"
    INSERT INTO import_candidate_pane_failure (content_hash, command, category, detail)
    SELECT :content_hash, :command, :category, :detail
    WHERE EXISTS (SELECT 1 FROM import_candidate_state WHERE content_hash = :content_hash)
    ON CONFLICT (content_hash) DO UPDATE SET
        command = excluded.command, category = excluded.category, detail = excluded.detail
"#
);

/// Forget the failure the pane states for `content_hash`'s last command.
pub(super) fn delete_pane_failure(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&DeletePaneFailureParams { content_hash })?;
    Ok(())
}

impl ImportTables {
    /// Store `failure` as the failure the pane states for the last command
    /// of the candidate at `key`, or none. The write reads the candidate's
    /// entry and standing itself. It refuses a candidate the import list
    /// doesn't show, and one whose files this device imported, which keeps
    /// no pane.
    pub async fn save_import_pane_failure(
        &self,
        key: &bae_import_base::CandidateKey,
        failure: Option<PaneFailure>,
    ) -> Result<(), bae_import_base::ImportError> {
        let key = key.clone();
        self.store
            .write(move |sql| {
                let sql = &sql;
                let entry = crate::release_groupings::load_candidate_entry_on(sql, &key)?
                    .filter(|entry| entry.listed())
                    .ok_or_else(|| bae_import_base::ImportError::Internal {
                        detail: format!("{key} is not a scanned folder candidate"),
                    })?;
                if let Some(release_id) = entry.imported {
                    return Err(bae_import_base::ImportError::FilesAlreadyImported { release_id });
                }
                let content_hash = entry.candidate.files.content_hash();
                let Some(PaneFailure { command, error }) = failure else {
                    return Ok(delete_pane_failure(sql, &content_hash)?);
                };
                // The row keeps the failure as text, so its fields end here.
                let UiError::Diagnostic { category, detail, fields: _ } = error;
                let affected = sql.run(&UpsertPaneFailureParams {
                    content_hash: &content_hash,
                    command: command_column(command),
                    category: category_column(category),
                    detail,
                })?;
                // The write read the candidate as listed, and a listed
                // candidate holds a state row.
                assert!(affected == 1, "the pane's failure has no candidate state row to hang off");
                Ok(())
            })
            .await
    }
}
