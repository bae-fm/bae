//! The library album a person picked for a candidate to join
//! (`import_candidate_album_pick`), over the one its records name.
//! Its table is `album_pick_rows.sql`, which every device's library holds.

use super::*;
use bae_store::WriteStatements as _;

// What the person picked for the album of each candidate they picked one for:
// the library album `picked_album_id`, or a new album when it is NULL.
coven::fragment!(
    AlbumPickRow { pick_hash: sql },
    r#"
    SELECT pick.content_hash AS pick_hash, pick.album_id AS picked_album_id
    FROM import_candidate_album_pick AS pick
"#
);

/// The album the person picked, from the pick row a candidate holds: with no
/// row they picked none, and the candidate joins the album its records name.
pub(super) fn album_pick_of(row: Option<AlbumPickRow>) -> bae_import_base::AlbumPick {
    match row {
        None => bae_import_base::AlbumPick::Records,
        Some(AlbumPickRow { picked_album_id: None, .. }) => bae_import_base::AlbumPick::New,
        Some(AlbumPickRow { picked_album_id: Some(album_id), .. }) => {
            bae_import_base::AlbumPick::Album { album_id }
        }
    }
}

coven::write!(
    DeleteAlbumPick(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_album_pick WHERE content_hash = :content_hash
"#
);

coven::write!(
    SetAlbumPick(content_hash: &'p str, album_id: Option<String>),
    r#"
    INSERT INTO import_candidate_album_pick (content_hash, album_id)
    VALUES (:content_hash, :album_id)
    ON CONFLICT (content_hash) DO UPDATE SET album_id = excluded.album_id
"#
);

/// Leave the candidate `content_hash` to the album its records name.
pub(super) fn delete_album_pick(sql: &WriteContext<'_>, content_hash: &str) -> Result<(), DbError> {
    sql.run(&DeleteAlbumPickParams { content_hash })?;
    Ok(())
}

impl ImportTables {
    /// Record `pick` for the candidate at `key`. Refused unless the write
    /// reads it as a release that may be worked on and edited. The table's
    /// foreign key refuses an album the library no longer holds.
    pub async fn set_candidate_album_pick(
        &self,
        key: &bae_import_base::CandidateKey,
        pick: bae_import_base::AlbumPick,
    ) -> Result<(), bae_import_base::ImportError> {
        let key = key.clone();
        self.store
            .write(move |sql| {
                let entry = crate::release_groupings::require_workable_on(&sql, &key)?;
                entry.standing().editable()?;
                let content_hash = entry.candidate.files.content_hash();
                // The person's decision about the candidate ends an owed check.
                super::picture_check_rows::delete_picture_check_on(&sql, &content_hash)?;
                let album_id = match pick {
                    bae_import_base::AlbumPick::Records => {
                        return Ok::<_, bae_import_base::ImportError>(delete_album_pick(
                            &sql,
                            &content_hash,
                        )?)
                    }
                    bae_import_base::AlbumPick::New => None,
                    bae_import_base::AlbumPick::Album { album_id } => Some(album_id),
                };
                sql.run(&SetAlbumPickParams { content_hash: &content_hash, album_id })?;
                Ok(())
            })
            .await
    }
}
