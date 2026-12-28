//! Each row of `import_album_link_wait` says that one link of a candidate to
//! the album its pressings share waits on a busy MusicBrainz. The link writes
//! and deletes its row, and the candidate's identify state reads whether any
//! of its links has one. No link outlives the process, so bae empties the
//! table when it opens the library. Its table is `album_link_waits.sql`.

use super::*;
use bae_store::WriteStatements;

/// The id of one link of a candidate to its album: the key of the row that says
/// the link waits on a busy MusicBrainz. Each link gets a new one as it starts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct AlbumLinkWaitId(String);

impl AlbumLinkWaitId {
    /// A new id from `ids`, which no other link has.
    pub fn new(ids: &dyn coven::IdSource) -> Self {
        Self(ids.new_id().to_string())
    }
}

// The candidates with a link to their album that waits on a busy MusicBrainz.
coven::fragment!(
    WaitingAlbumLinks { linking_key: sql },
    r#"SELECT waiting.candidate_key AS linking_key FROM import_album_link_wait AS waiting"#
);

coven::write!(
    KeepAlbumLinkWait(link_id: &'p str, candidate_key: &'p bae_import_base::CandidateKey),
    r#"
    INSERT INTO import_album_link_wait (link_id, candidate_key)
    VALUES (:link_id, :candidate_key)
    ON CONFLICT (link_id) DO NOTHING
"#
);

coven::write!(
    DeleteAlbumLinkWait(link_id: &'p str),
    r#"DELETE FROM import_album_link_wait WHERE link_id = :link_id"#
);

coven::write!(DeleteAllAlbumLinkWaits, r#"DELETE FROM import_album_link_wait"#);

impl ImportTables {
    /// Write whether `link`, a link of `candidate_key` to its album, waits on a
    /// busy MusicBrainz now.
    pub async fn set_album_link_waiting(
        &self,
        link: &AlbumLinkWaitId,
        candidate_key: &bae_import_base::CandidateKey,
        waiting: bool,
    ) -> Result<(), DbError> {
        let (link, candidate_key) = (link.clone(), candidate_key.clone());
        self.store
            .call(move |sql| {
                if waiting {
                    sql.run(&KeepAlbumLinkWaitParams {
                        link_id: &link.0,
                        candidate_key: &candidate_key,
                    })?;
                } else {
                    sql.run(&DeleteAlbumLinkWaitParams { link_id: &link.0 })?;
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
