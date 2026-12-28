//! Each row of `import_release_save_wait` says that a release editor's save
//! waits on a busy MusicBrainz, keyed by the save's id. The save writes and
//! deletes the row, and the editor that shows the save reads it. No save
//! outlives the process, so bae empties the table when it opens the library.
//! Its table is `release_save_waits.sql`.

use super::*;
use bae_import_base::ReleaseSaveId;
use bae_store::WriteStatements;

// Whether the save `:save` waits on a busy MusicBrainz.
coven::read!(
    WaitOfSave(save: String) { waiting: bool },
    r#"
    SELECT EXISTS (
        SELECT 1
        FROM import_release_save_wait AS kept
        WHERE kept.save_id = :save) AS waiting
"#
);

coven::write!(
    KeepSaveWait(save: &'p str),
    r#"
    INSERT INTO import_release_save_wait (save_id)
    VALUES (:save)
    ON CONFLICT (save_id) DO NOTHING
"#
);

coven::write!(
    DeleteSaveWait(save: &'p str),
    r#"DELETE FROM import_release_save_wait WHERE save_id = :save"#
);

coven::write!(DeleteAllSaveWaits, r#"DELETE FROM import_release_save_wait"#);

impl ImportTables {
    /// Write whether `save` waits on a busy MusicBrainz now.
    pub async fn set_release_save_waiting(
        &self,
        save: &ReleaseSaveId,
        waiting: bool,
    ) -> Result<(), DbError> {
        let save = save.clone();
        self.store
            .call(move |sql| {
                if waiting {
                    sql.run(&KeepSaveWaitParams { save: save.as_str() })?;
                } else {
                    sql.run(&DeleteSaveWaitParams { save: save.as_str() })?;
                }
                Ok(())
            })
            .await
    }

    /// Delete every save's wait: what the library opens with, since no save
    /// outlives the process that wrote its wait.
    pub async fn clear_release_save_waits(&self) -> Result<(), DbError> {
        self.store
            .call(|sql| {
                sql.run(&DeleteAllSaveWaitsParams {})?;
                Ok(())
            })
            .await
    }

    /// Whether `save` waits on a busy MusicBrainz, live.
    pub fn subscribe_release_save_wait(
        &self,
        save: &ReleaseSaveId,
    ) -> coven::LiveQuery<bool, DbError> {
        let statement = WaitOfSaveParams { save: save.as_str().to_string() };
        self.store.subscribe_row(statement).process(|row| Ok(row.waiting))
    }
}
