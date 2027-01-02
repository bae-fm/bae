//! Each row of `import_album_link_wait` says that one link of a candidate to the
//! album its pressings share waits on a busy MusicBrainz. The link writes it,
//! and the candidate's identify state reads whether it has one. No link outlives the process,
//! so bae empties the table when it opens the library. Its table is
//! `album_link_waits.sql`.

use super::*;
use bae_store::WriteStatements;

// The candidates with a link to their album that waits on a busy MusicBrainz.
coven::fragment!(
    WaitingAlbumLinks { linking_key: sql },
    r#"SELECT waiting.candidate_key AS linking_key FROM import_album_link_wait AS waiting"#
);

coven::write!(
    KeepAlbumLinkWait(candidate_key: &'p bae_import_base::CandidateKey, link_work: i64),
    r#"
    INSERT INTO import_album_link_wait (candidate_key, link_work)
    VALUES (:candidate_key, :link_work)
    ON CONFLICT (candidate_key, link_work) DO NOTHING
"#
);

coven::write!(
    DeleteAlbumLinkWait(candidate_key: &'p bae_import_base::CandidateKey, link_work: i64),
    r#"
    DELETE FROM import_album_link_wait
    WHERE candidate_key = :candidate_key AND link_work = :link_work
"#
);

coven::write!(DeleteAllAlbumLinkWaits, r#"DELETE FROM import_album_link_wait"#);

impl ImportTables {
    /// Write whether the link of `candidate_key` to its album whose release
    /// reads are the work `link_work` waits on a busy MusicBrainz now.
    pub async fn set_album_link_waiting(
        &self,
        candidate_key: &bae_import_base::CandidateKey,
        link_work: u64,
        waiting: bool,
    ) -> Result<(), DbError> {
        let candidate_key = candidate_key.clone();
        let link_work = bae_store::query::to_i64(link_work, "the work of an album link")?;
        self.store
            .call(move |sql| {
                if waiting {
                    sql.run(&KeepAlbumLinkWaitParams { candidate_key: &candidate_key, link_work })?;
                } else {
                    sql.run(&DeleteAlbumLinkWaitParams {
                        candidate_key: &candidate_key,
                        link_work,
                    })?;
                }
                Ok(())
            })
            .await
    }

    /// Delete every link's wait: what the library opens with, since no link
    /// outlives the process that wrote its wait.
    pub async fn clear_album_link_waits(&self) -> Result<(), DbError> {
        self.store
            .call(|sql| {
                sql.run(&DeleteAllAlbumLinkWaitsParams {})?;
                Ok(())
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// Refuse the delete of each link's wait, in the library file in
    /// `directory`, as a full disk would.
    pub async fn refuse_album_link_wait_ends_for_test(directory: &std::path::Path) {
        let refused = "CREATE TRIGGER refuse_album_link_wait_ends BEFORE DELETE ON \
                       import_album_link_wait \
                       BEGIN SELECT RAISE(ABORT, 'planted: no wait ends'); END;";
        Self::plant_in_album_link_waits_for_test(directory, refused).await;
    }

    /// Undo [`Self::refuse_album_link_wait_ends_for_test`].
    pub async fn take_album_link_wait_ends_for_test(directory: &std::path::Path) {
        let repair = "DROP TRIGGER refuse_album_link_wait_ends;";
        Self::plant_in_album_link_waits_for_test(directory, repair).await;
    }

    async fn plant_in_album_link_waits_for_test(directory: &std::path::Path, damage: &'static str) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_album_link_wait",
                damage,
            )
        })
        .await;
    }
}
