//! The check against its pictures that a candidate's stored answer is owed
//! (`import_candidate_picture_check`), with what the candidate had before the
//! answer's pick and the releases that state names
//! (`import_candidate_earlier_release`). Identification answers a folder
//! before reading its pictures; the check reads them and answers again. Its
//! tables are `picture_check_rows.sql`, which every device's library holds.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::records::LookupRef;
use bae_catalogs::remote_image::{RemoteImage, RemoteImageSet};
use bae_import_base::cover_art::PreparedCover;
use bae_import_base::candidate_standing::MetadataAuthor;
use bae_import_base::{
    CandidateDraft, CandidateKey, CandidateMetadataDraft, Credited, MetadataProvenance,
    PersonAssignment, ReleaseLink, TrackPersonAssignments,
};
use bae_store::{statement_optional, statement_rows, WriteStatements as _};
use bae_util::content_type::ContentType;
use serde::{Deserialize, Serialize};

/// The check a candidate's stored answer is owed: its unread mark.
#[derive(Debug, Clone, PartialEq)]
pub struct PictureCheck {
    /// Names one owed check: a check's write lands only while the mark it ran
    /// for is stored.
    pub check_id: String,
    /// Whether the stored answer picked one release.
    pub picked: bool,
    pub earlier: EarlierState,
}

/// What a candidate had before the pick of an answer reached without its
/// pictures: what the check decides again from, and goes back to when no
/// single match is left.
#[derive(Debug, Clone, PartialEq)]
pub struct EarlierState {
    pub metadata: CandidateMetadataDraft,
    pub author: MetadataAuthor,
    pub link: Option<ReleaseLink>,
}

impl EarlierState {
    /// The releases the state's link and provenance name, which stay stored
    /// while the state does.
    fn releases(&self) -> Vec<&LookupRef> {
        let linked =
            self.link.as_ref().and_then(ReleaseLink::pressing).into_iter().flat_map(|p| p.claimed());
        let read = match &self.metadata.provenance {
            Some(MetadataProvenance::ExternalRelease { record }) => Some(record),
            Some(MetadataProvenance::FileMetadata) | None => None,
        };
        linked.chain(read).collect()
    }
}

/// An earlier state as its row holds it, but for a catalog cover's bytes.
#[derive(Serialize, Deserialize)]
struct StoredEarlier {
    draft: CandidateDraft,
    author: MetadataAuthor,
    provenance: Option<MetadataProvenance>,
    link: Option<ReleaseLink>,
    cover: Option<StoredEarlierCover>,
}

#[derive(Serialize, Deserialize)]
enum StoredEarlierCover {
    Remote { image: RemoteImageSet, source: Catalog, content_type: String },
    Local(String),
    Embedded(String),
}

coven::write!(
    UpsertPictureCheck(
        content_hash: &'p str,
        check_id: &'p str,
        picked: bool,
        earlier: String,
        earlier_cover: Option<&'p [u8]>,
    ),
    r#"
    INSERT INTO import_candidate_picture_check
        (content_hash, check_id, picked, earlier, earlier_cover)
    VALUES (:content_hash, :check_id, :picked, :earlier, :earlier_cover)
    ON CONFLICT (content_hash) DO UPDATE SET
        check_id = excluded.check_id, picked = excluded.picked
"#
);

coven::write!(
    InsertEarlierRelease(content_hash: &'p str, source: &'p str, release_id: &'p str),
    r#"
    INSERT INTO import_candidate_earlier_release (content_hash, source, release_id)
    VALUES (:content_hash, :source, :release_id)
    ON CONFLICT DO NOTHING
"#
);

coven::write!(
    DeletePictureCheck(content_hash: &'p str),
    r#"
    DELETE FROM import_candidate_picture_check WHERE content_hash = :content_hash
"#
);

coven::write!(
    DeletePictureCheckOfCandidate(candidate_key: &'p CandidateKey),
    r#"
    DELETE FROM import_candidate_picture_check
    WHERE content_hash IN (
        SELECT scan.content_hash
        FROM @crate::folder_scans::row_fragments::ScanContent AS scan
        WHERE scan.candidate_key = :candidate_key)
"#
);

coven::write!(
    MarkPicturesRead(content_hash: &'p str),
    r#"
    UPDATE import_candidate_state SET pictures_read = 1 WHERE content_hash = :content_hash
"#
);

coven::read!(
    PicturesReadOf(content_hash: String) { pictures_read: bool },
    r#"
    SELECT state.pictures_read
    FROM import_candidate_state AS state
    WHERE state.content_hash = :content_hash
"#
);

coven::read!(
    PictureCheckOf(content_hash: String) {
        check_id: String,
        picked: bool,
        earlier: String,
        earlier_cover: Option<Vec<u8>>,
    },
    r#"
    SELECT owed.check_id, owed.picked, owed.earlier, owed.earlier_cover
    FROM import_candidate_picture_check AS owed
    WHERE owed.content_hash = :content_hash
"#
);

// Every owed check, with the copy of its files the candidate's state names and
// those files' revision.
coven::read!(
    OwedPictureChecks {
        content_hash: String,
        candidate_key: CandidateKey,
        edit_revision: i64,
        picked: bool,
    },
    r#"
    SELECT owed.content_hash, state.candidate_key, state.edit_revision, owed.picked
    FROM import_candidate_picture_check AS owed
    JOIN import_candidate_state AS state ON state.content_hash = owed.content_hash
    ORDER BY owed.content_hash
"#
);

// The artists among `ids`, a JSON array, that the library holds.
coven::read!(
    HeldArtists(ids: String) { person_id: String },
    r#"
    SELECT artist.person_id
    FROM @bae_records::records::spread_fragments::PersonRow AS artist
    WHERE artist.person_id IN (SELECT picked.value FROM json_each(:ids) AS picked)
"#
);

/// Store `check` as the candidate's. A mark already stored keeps its earlier
/// state, which `check` must carry as it is, and takes the new name and pick.
/// The caller stores the mark before it rewrites the link and provenance the
/// earlier state is read from, so the releases they name stay stored.
pub(super) fn store_picture_check_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
    check: &PictureCheck,
) -> Result<(), DbError> {
    let PictureCheck { check_id, picked, earlier } = check;
    let (cover, bytes) = match &earlier.metadata.cover {
        None => (None, None),
        Some(PreparedCover::Local(file_id)) => {
            (Some(StoredEarlierCover::Local(file_id.clone())), None)
        }
        Some(PreparedCover::Embedded(hash)) => {
            (Some(StoredEarlierCover::Embedded(hash.clone())), None)
        }
        Some(PreparedCover::Remote { image, source, fetched }) => (
            Some(StoredEarlierCover::Remote {
                image: image.clone(),
                source: *source,
                content_type: fetched.content_type.as_str().to_string(),
            }),
            Some(fetched.bytes.as_slice()),
        ),
    };
    let stored = StoredEarlier {
        draft: earlier.metadata.draft.clone(),
        author: earlier.author,
        provenance: earlier.metadata.provenance.clone(),
        link: earlier.link.clone(),
        cover,
    };
    let stored = serde_json::to_string(&stored)
        .map_err(|error| DbError::encode("a candidate's earlier state", error))?;
    sql.run(&UpsertPictureCheckParams {
        content_hash,
        check_id,
        picked: *picked,
        earlier: stored,
        earlier_cover: bytes,
    })?;
    for release in earlier.releases() {
        sql.run(&InsertEarlierReleaseParams {
            content_hash,
            source: release.catalog().as_str(),
            release_id: release.key(),
        })?;
    }
    Ok(())
}

/// Forget the check the candidate `content_hash` is owed, with its earlier
/// state. The caller rewrites what goes back to that state first.
pub(super) fn delete_picture_check_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&DeletePictureCheckParams { content_hash })?;
    Ok(())
}

/// [`delete_picture_check_on`] for the files the scan holds at
/// `candidate_key`, inside the write of a person's decision about them.
pub(crate) fn delete_picture_check_of_candidate_on(
    sql: &WriteContext<'_>,
    candidate_key: &CandidateKey,
) -> Result<(), DbError> {
    sql.run(&DeletePictureCheckOfCandidateParams { candidate_key })?;
    Ok(())
}

/// Record that the candidate has been answered with its pictures read.
pub(super) fn mark_pictures_read_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&MarkPicturesReadParams { content_hash })?;
    Ok(())
}

/// The check the candidate `content_hash` is owed. A picked artist of its
/// earlier draft that the library no longer holds is left out, as the draft's
/// own rows leave one out.
pub(super) fn load_picture_check_on(
    sql: &impl bae_store::ReadStatements,
    content_hash: &str,
) -> Result<Option<PictureCheck>, DbError> {
    let request = PictureCheckOfParams { content_hash: content_hash.to_string() };
    let Some(row) = statement_optional(sql, &request)? else {
        return Ok(None);
    };
    let mut stored: StoredEarlier = serde_json::from_str(&row.earlier).map_err(|error| {
        DbError::unreadable_json("a candidate's earlier state", &row.earlier, error)
    })?;
    drop_artists_not_held(sql, &mut stored.draft)?;
    let cover = match stored.cover {
        None => None,
        Some(StoredEarlierCover::Local(file_id)) => Some(PreparedCover::Local(file_id)),
        Some(StoredEarlierCover::Embedded(hash)) => Some(PreparedCover::Embedded(hash)),
        Some(StoredEarlierCover::Remote { image, source, content_type }) => {
            let bytes = row.earlier_cover.ok_or_else(|| {
                DbError::unreadable("the bytes of an earlier catalog cover", &image.url)
            })?;
            let content_type = ContentType::from_mime(&content_type);
            Some(PreparedCover::Remote { image, source, fetched: RemoteImage { content_type, bytes } })
        }
    };
    Ok(Some(PictureCheck {
        check_id: row.check_id,
        picked: row.picked,
        earlier: EarlierState {
            metadata: CandidateMetadataDraft {
                draft: stored.draft,
                provenance: stored.provenance,
                cover,
            },
            author: stored.author,
            link: stored.link,
        },
    }))
}

fn drop_artists_not_held(
    sql: &impl bae_store::ReadStatements,
    draft: &mut CandidateDraft,
) -> Result<(), DbError> {
    let track_credits = draft.tracks.iter().flat_map(|track| match &track.edit.person_assignments {
        TrackPersonAssignments::Explicit(credits) => credits.as_slice(),
        TrackPersonAssignments::AlbumPeople => &[],
    });
    let picked: Vec<&str> = draft
        .album_person_assignments
        .iter()
        .chain(track_credits)
        .filter_map(picked_artist)
        .collect();
    if picked.is_empty() {
        return Ok(());
    }
    let ids = serde_json::Value::from(picked).to_string();
    let held: std::collections::HashSet<String> = statement_rows(sql, &HeldArtistsParams { ids })?
        .into_iter()
        .map(|row| row.person_id)
        .collect();
    let keep = |credited: &Credited| picked_artist(credited).is_none_or(|id| held.contains(id));
    draft.album_person_assignments.retain(keep);
    for track in &mut draft.tracks {
        if let TrackPersonAssignments::Explicit(credits) = &mut track.edit.person_assignments {
            credits.retain(keep);
            // A track left with no credit of its own takes its album's artists.
            if credits.is_empty() {
                track.edit.person_assignments = TrackPersonAssignments::AlbumPeople;
            }
        }
    }
    Ok(())
}

fn picked_artist(credited: &Credited) -> Option<&str> {
    match &credited.artist {
        PersonAssignment::Picked { artist, .. } => Some(&artist.person_id),
        PersonAssignment::Credit { .. } => None,
    }
}

/// One owed check, as the queue of checks reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OwedPictureCheck {
    pub candidate_key: CandidateKey,
    /// The files the stored answer is of.
    pub files: bae_import_base::candidate_standing::CandidateFiles,
    /// Whether the stored answer picked one release.
    pub picked: bool,
}

impl ImportTables {
    /// The check the candidate `content_hash` is owed.
    pub async fn load_picture_check(
        &self,
        content_hash: &str,
    ) -> Result<Option<PictureCheck>, DbError> {
        let content_hash = content_hash.to_string();
        self.store.read(move |sql| load_picture_check_on(&sql, &content_hash)).await
    }

    /// Every owed check.
    pub async fn owed_picture_checks(&self) -> Result<Vec<OwedPictureCheck>, DbError> {
        self.store
            .read(move |sql| {
                statement_rows(&sql, &OwedPictureChecksParams {})?
                    .into_iter()
                    .map(|row| {
                        Ok(OwedPictureCheck {
                            candidate_key: row.candidate_key,
                            files: bae_import_base::candidate_standing::CandidateFiles {
                                content_hash: row.content_hash,
                                file_edit_revision: to_u64(
                                    row.edit_revision,
                                    "candidate edit revision",
                                )?,
                            },
                            picked: row.picked,
                        })
                    })
                    .collect()
            })
            .await
    }

    /// Whether the candidate `content_hash` has been answered with its
    /// pictures read.
    pub async fn pictures_read(&self, content_hash: &str) -> Result<bool, DbError> {
        let request = PicturesReadOfParams { content_hash: content_hash.to_string() };
        self.store
            .read(move |sql| {
                Ok(statement_optional(&sql, &request)?.is_some_and(|row| row.pictures_read))
            })
            .await
    }
}
