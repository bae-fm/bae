//! Each row of `import_album_link_wait` says that linking a candidate to the
//! album its pressings share waits on a busy MusicBrainz. The link writes and
//! deletes the row, and the candidate's identify state reads it. No link
//! outlives the process, so bae empties the table when it opens the library.
//! Its table is `album_link_waits.sql`.

use super::*;
use bae_store::WriteStatements;

// The candidates whose link to their album waits on a busy MusicBrainz.
coven::fragment!(
    WaitingAlbumLinks { linking_key: sql },
    r#"SELECT waiting.candidate_key AS linking_key FROM import_album_link_wait AS waiting"#
);

coven::write!(
    KeepAlbumLinkWait(candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    INSERT INTO import_album_link_wait (candidate_key)
    VALUES (:candidate_key)
    ON CONFLICT (candidate_key) DO NOTHING
"#
);

coven::write!(
    DeleteAlbumLinkWait(candidate_key: &'p bae_import_base::CandidateKey),
    r#"DELETE FROM import_album_link_wait WHERE candidate_key = :candidate_key"#
);

coven::write!(DeleteAllAlbumLinkWaits, r#"DELETE FROM import_album_link_wait"#);

impl ImportTables {
    /// Write whether linking `candidate_key` to its album waits on a busy
    /// MusicBrainz now.
    pub async fn set_album_link_waiting(
        &self,
        candidate_key: &bae_import_base::CandidateKey,
        waiting: bool,
    ) -> Result<(), DbError> {
        let candidate_key = candidate_key.clone();
        self.store
            .call(move |sql| {
                if waiting {
                    sql.run(&KeepAlbumLinkWaitParams { candidate_key: &candidate_key })?;
                } else {
                    sql.run(&DeleteAlbumLinkWaitParams { candidate_key: &candidate_key })?;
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
