//! The check against its pictures that a candidate's stored answer is owed
//! (`import_candidate_picture_check`), with what the candidate had before the
//! answer's pick, what the answer's run asked and got, and the releases the
//! two name (`import_candidate_check_release`). Identification answers a
//! folder before reading its pictures; the check reads them and answers
//! again. Its tables are `picture_check_rows.sql`, which every device's library holds.

use super::pick_cover_rows::StoredPickCover;
use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::records::LookupRef;
use bae_catalogs::remote_image::{ArchiveCover, RemoteImage, RemoteImageSet};
use bae_identify::RunLookups;
use bae_import_base::candidate_standing::MetadataAuthor;
use bae_import_base::cover_art::{PickFetch, PreparedCover};
use bae_import_base::{
    CandidateDraft, CandidateKey, CandidateMetadataDraft, Credited, MetadataProvenance,
    PersonAssignment, ReleaseLink, TrackPersonAssignments,
};
use bae_store::{statement_optional, WriteStatements as _};
use bae_util::content_type::ContentType;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The check a candidate's stored answer is owed: its unread mark.
#[derive(Debug, Clone, PartialEq)]
pub struct PictureCheck {
    /// Names one owed check: a check's write lands only while the mark it ran
    /// for is stored.
    pub check_id: String,
    /// The release the stored answer picked, where it picked one.
    pub pick: Option<OwedPick>,
    pub earlier: EarlierState,
    /// What the stored answer's run asked and got, which the check starts
    /// from.
    pub asked: RunLookups,
}

/// The pick of an answer that a check is owed for.
#[derive(Debug, Clone, PartialEq)]
pub struct OwedPick {
    /// The covers of the picked release, in the order a fetch tries them.
    pub covers: Vec<ArchiveCover>,
    /// Whether a fetch of them ended, with a picture or with none.
    pub cover_fetch_ended: bool,
}

/// What a candidate had before the pick of an answer reached without its
/// pictures: what the check decides again from, and goes back to when no
/// single match is left.
#[derive(Debug, Clone, PartialEq)]
pub struct EarlierState {
    pub metadata: CandidateMetadataDraft,
    pub author: MetadataAuthor,
    pub link: Option<ReleaseLink>,
    /// The cover of the state's pick that its draft did not have: still to
    /// fetch, or failed. Going back to the state stores it again.
    pub pick_cover: Option<PickCover>,
}

impl EarlierState {
    /// The releases the state's link and provenance name, which stay stored
    /// while the state does.
    fn releases(&self) -> Vec<&LookupRef> {
        let linked = self
            .link
            .as_ref()
            .and_then(ReleaseLink::pressing)
            .into_iter()
            .flat_map(|p| p.claimed());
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
    pick_cover: Option<StoredPickCover>,
}

#[derive(Serialize, Deserialize)]
enum StoredEarlierCover {
    Remote {
        image: RemoteImageSet,
        source: Catalog,
        content_type: String,
        pick_fetch: Option<PickFetch>,
    },
    Local(String),
    Embedded(String),
}

coven::write!(
    UpsertPictureCheck(
        content_hash: &'p str,
        check_id: &'p str,
        covers: Option<String>,
        cover_fetch_ended: bool,
        asked: String,
        earlier: String,
        earlier_cover: Option<&'p [u8]>,
    ),
    r#"
    INSERT INTO import_candidate_picture_check
        (content_hash, check_id, covers, cover_fetch_ended, asked, earlier, earlier_cover)
    VALUES (:content_hash, :check_id, :covers, :cover_fetch_ended, :asked, :earlier,
        :earlier_cover)
    ON CONFLICT (content_hash) DO UPDATE SET
        check_id = excluded.check_id, covers = excluded.covers,
        cover_fetch_ended = excluded.cover_fetch_ended, asked = excluded.asked, stopped = NULL
"#
);

coven::write!(
    InsertCheckRelease(content_hash: &'p str, source: &'p str, release_id: &'p str),
    r#"
    INSERT INTO import_candidate_check_release (content_hash, source, release_id)
    VALUES (:content_hash, :source, :release_id)
    ON CONFLICT DO NOTHING
"#
);

// Drop the candidate's check releases that are not among `kept`, a JSON array
// of catalog and release id pairs.
coven::write!(
    DeleteOtherCheckReleases(content_hash: &'p str, kept: String),
    r#"
    DELETE FROM import_candidate_check_release
    WHERE content_hash = :content_hash AND (source, release_id) NOT IN (
        SELECT json_extract(kept.value, '$[0]'), json_extract(kept.value, '$[1]')
        FROM json_each(:kept) AS kept)
"#
);

coven::write!(
    MarkCoverFetchEnded(content_hash: &'p str),
    r#"
    UPDATE import_candidate_picture_check SET cover_fetch_ended = 1
    WHERE content_hash = :content_hash AND covers IS NOT NULL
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
    MarkPicturesRead(content_hash: &'p str, pictures_read: bool),
    r#"
    UPDATE import_candidate_state SET pictures_read = :pictures_read
    WHERE content_hash = :content_hash AND pictures_read <> :pictures_read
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

// The check of each of `files`, with `held_artists`, a JSON array of the artists
// its earlier state names that the library holds.
coven::fragment!(
    StoredPictureCheck with files(content_hash TEXT) {
        checked_hash: sql,
        check_id: String,
        covers: Option<String>,
        cover_fetch_ended: bool,
        asked: String,
        earlier: String,
        earlier_cover: Option<Vec<u8>>,
        held_artists: String
    },
    r#"
    SELECT owed.content_hash AS checked_hash, owed.check_id, owed.covers,
        owed.cover_fetch_ended, owed.asked, owed.earlier, owed.earlier_cover,
        (SELECT json_group_array(artist.person_id)
         FROM @bae_records::records::spread_fragments::PersonRow AS artist
         WHERE artist.person_id IN (
             SELECT named.value FROM json_tree(owed.earlier) AS named
             WHERE named.key = 'person_id')) AS held_artists
    FROM files
    CROSS JOIN import_candidate_picture_check AS owed ON owed.content_hash = files.content_hash
"#
);

coven::read!(
    PictureCheckOf(content_hash: String),
    r#"
    SELECT stored.*
    FROM @crate::import_state::picture_check_rows::StoredPictureCheck(
        files: (SELECT :content_hash AS content_hash)) AS stored
"#
);

/// Store `check` as the candidate's. A mark already stored keeps its earlier
/// state, which `check` must carry as it is, and takes the new name, pick and
/// lookups, with the releases those lookups read in place of its own.
/// The caller stores the mark before it rewrites the link and provenance the
/// earlier state is read from, so the releases they name stay stored.
pub(super) fn store_picture_check_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
    check: &PictureCheck,
) -> Result<(), DbError> {
    let PictureCheck { check_id, pick, earlier, asked } = check;
    let covers = pick
        .as_ref()
        .map(|pick| serde_json::to_string(&pick.covers))
        .transpose()
        .map_err(|error| DbError::encode("a picked release's covers", error))?;
    let (cover, bytes) = match &earlier.metadata.cover {
        None => (None, None),
        Some(PreparedCover::Local(file_id)) => {
            (Some(StoredEarlierCover::Local(file_id.clone())), None)
        }
        Some(PreparedCover::Embedded(hash)) => {
            (Some(StoredEarlierCover::Embedded(hash.clone())), None)
        }
        Some(PreparedCover::Remote { image, source, fetched, pick_fetch }) => (
            Some(StoredEarlierCover::Remote {
                image: image.clone(),
                source: *source,
                content_type: fetched.content_type.as_str().to_string(),
                pick_fetch: pick_fetch.clone(),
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
        pick_cover: earlier.pick_cover.as_ref().map(StoredPickCover::of),
    };
    let stored = serde_json::to_string(&stored)
        .map_err(|error| DbError::encode("a candidate's earlier state", error))?;
    let stored_asked = serde_json::to_string(asked)
        .map_err(|error| DbError::encode("what an answer's run asked", error))?;
    sql.run(&UpsertPictureCheckParams {
        content_hash,
        check_id,
        covers,
        cover_fetch_ended: pick.as_ref().is_some_and(|pick| pick.cover_fetch_ended),
        asked: stored_asked,
        earlier: stored,
        earlier_cover: bytes,
    })?;
    let kept: Vec<(&str, &str)> = earlier
        .releases()
        .into_iter()
        .chain(asked.releases_read())
        .map(|release| (release.catalog().as_str(), release.key()))
        .collect();
    for &(source, release_id) in &kept {
        sql.run(&InsertCheckReleaseParams { content_hash, source, release_id })?;
    }
    let kept = serde_json::to_string(&kept)
        .map_err(|error| DbError::encode("the releases a check keeps", error))?;
    sql.run(&DeleteOtherCheckReleasesParams { content_hash, kept })?;
    Ok(())
}

/// Record that a fetch of the covers of the owed answer's pick ended, where
/// the candidate `content_hash` is owed a check of an answer that picked.
pub(super) fn mark_cover_fetch_ended_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
) -> Result<(), DbError> {
    sql.run(&MarkCoverFetchEndedParams { content_hash })?;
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

/// Record whether the candidate's stored signals include what its pictures
/// say, inside the write that stores or clears them.
pub(super) fn mark_pictures_read_on(
    sql: &WriteContext<'_>,
    content_hash: &str,
    pictures_read: bool,
) -> Result<(), DbError> {
    sql.run(&MarkPicturesReadParams { content_hash, pictures_read })?;
    Ok(())
}

/// The check the candidate `content_hash` is owed.
pub(super) fn load_picture_check_on(
    sql: &impl bae_store::ReadStatements,
    content_hash: &str,
) -> Result<Option<PictureCheck>, DbError> {
    let request = PictureCheckOfParams { content_hash: content_hash.to_string() };
    statement_optional(sql, &request)?.map(|row| picture_check_of(row.stored)).transpose()
}

/// The check that `row` stores. A picked artist of its earlier draft that the
/// library no longer holds is left out, as the draft's own rows leave one out.
pub(super) fn picture_check_of(row: StoredPictureCheck) -> Result<PictureCheck, DbError> {
    let mut stored: StoredEarlier = serde_json::from_str(&row.earlier).map_err(|error| {
        DbError::unreadable_json("a candidate's earlier state", &row.earlier, error)
    })?;
    let held: HashSet<String> = serde_json::from_str(&row.held_artists).map_err(|error| {
        DbError::unreadable_json("the artists an earlier state names", &row.held_artists, error)
    })?;
    drop_artists_not_held(&mut stored.draft, &held);
    let cover = match stored.cover {
        None => None,
        Some(StoredEarlierCover::Local(file_id)) => Some(PreparedCover::Local(file_id)),
        Some(StoredEarlierCover::Embedded(hash)) => Some(PreparedCover::Embedded(hash)),
        Some(StoredEarlierCover::Remote { image, source, content_type, pick_fetch }) => {
            let bytes = row.earlier_cover.ok_or_else(|| {
                DbError::unreadable("the bytes of an earlier catalog cover", &image.url)
            })?;
            let content_type = ContentType::from_mime(&content_type);
            Some(PreparedCover::Remote {
                image,
                source,
                fetched: RemoteImage { content_type, bytes },
                pick_fetch,
            })
        }
    };
    let pick = row
        .covers
        .map(|covers| {
            serde_json::from_str(&covers)
                .map(|parsed| OwedPick { covers: parsed, cover_fetch_ended: row.cover_fetch_ended })
                .map_err(|error| {
                    DbError::unreadable_json("a picked release's covers", &covers, error)
                })
        })
        .transpose()?;
    let asked = serde_json::from_str(&row.asked).map_err(|error| {
        DbError::unreadable_json("what an answer's run asked", &row.asked, error)
    })?;
    Ok(PictureCheck {
        check_id: row.check_id,
        asked,
        pick,
        earlier: EarlierState {
            metadata: CandidateMetadataDraft {
                draft: stored.draft,
                provenance: stored.provenance,
                cover,
            },
            author: stored.author,
            link: stored.link,
            pick_cover: stored.pick_cover.map(StoredPickCover::pick_cover).transpose()?,
        },
    })
}

fn drop_artists_not_held(draft: &mut CandidateDraft, held: &HashSet<String>) {
    let keep = |credited: &Credited| match &credited.artist {
        PersonAssignment::Picked { artist, .. } => held.contains(&artist.person_id),
        PersonAssignment::Credit { .. } => true,
    };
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

    /// Store `signals` for the candidate `content_hash` as ones that include
    /// what its pictures say, with no answer, as a test starts from.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn plant_picture_clues(
        &self,
        content_hash: &str,
        signals: bae_identify::signals::SettledSignals,
    ) -> Result<(), DbError> {
        let content_hash = content_hash.to_string();
        self.store
            .call(move |sql| {
                super::signal_rows::store_candidate_signals(sql, &content_hash, &signals)?;
                mark_pictures_read_on(sql, &content_hash, true)
            })
            .await
    }

    /// Whether the stored signals of the candidate `content_hash` include what
    /// its pictures say.
    pub async fn pictures_read(&self, content_hash: &str) -> Result<bool, DbError> {
        let request = PicturesReadOfParams { content_hash: content_hash.to_string() };
        self.store
            .read(move |sql| {
                Ok(statement_optional(&sql, &request)?.is_some_and(|row| row.pictures_read))
            })
            .await
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl crate::ImportTables {
    /// Run `damage`, which a test plants, on the library file in `directory`.
    async fn plant_in_picture_checks_for_test(directory: &std::path::Path, damage: &'static str) {
        let directory = directory.to_path_buf();
        bae_util::test_spawn::on_blocking_pool(move || {
            bae_store::test_fixtures::planted_damage::plant_in_library_file(
                &directory,
                "import_candidate_standing",
                damage,
            )
        })
        .await;
    }

    /// Plant damage for a test: every write that would end an owed check, in
    /// the library under `directory`, fails, as a full disk fails it.
    pub async fn fail_check_writes_for_test(directory: &std::path::Path) {
        let refused = "CREATE TRIGGER fail_check_write BEFORE DELETE ON \
                       import_candidate_picture_check \
                       BEGIN SELECT RAISE(ABORT, 'the disk is full'); END;";
        Self::plant_in_picture_checks_for_test(directory, refused).await;
    }

    /// Refuse each write of what stopped a check, in the library file in
    /// `directory`, as a full disk would.
    pub async fn refuse_check_stops_for_test(directory: &std::path::Path) {
        let refused = "CREATE TRIGGER refuse_unreached_check BEFORE UPDATE ON \
                       import_candidate_picture_check WHEN NEW.stopped IS NOT NULL \
                       BEGIN SELECT RAISE(ABORT, 'planted: no stop is stored'); END;
                       CREATE TRIGGER refuse_failed_check BEFORE INSERT ON \
                       import_candidate_standing WHEN NEW.identification = 'not_written' \
                       BEGIN SELECT RAISE(ABORT, 'planted: no stop is stored'); END;";
        Self::plant_in_picture_checks_for_test(directory, refused).await;
    }

    /// Plant damage for a test: what each owed check's first run asked, in the
    /// library under `directory`, is stored as no such value, so every read of a
    /// check fails.
    pub async fn damage_picture_checks_for_test(directory: &std::path::Path) {
        let damage = "UPDATE import_candidate_picture_check SET asked = '[]';";
        Self::plant_in_picture_checks_for_test(directory, damage).await;
    }

    /// Undo [`Self::refuse_check_stops_for_test`].
    pub async fn take_check_stops_for_test(directory: &std::path::Path) {
        let repair = "DROP TRIGGER refuse_unreached_check; DROP TRIGGER refuse_failed_check;";
        Self::plant_in_picture_checks_for_test(directory, repair).await;
    }

    /// Fail each read and write of the owed checks, in the library file in
    /// `directory`.
    pub async fn lose_picture_checks_for_test(directory: &std::path::Path) {
        // A rename that leaves the triggers and the views as they are, which
        // SQLite otherwise reads again with functions this connection lacks.
        let lost = "PRAGMA legacy_alter_table = ON;
                    ALTER TABLE import_candidate_picture_check RENAME TO lost_picture_check;";
        Self::plant_in_picture_checks_for_test(directory, lost).await;
    }

    /// Undo [`Self::lose_picture_checks_for_test`].
    pub async fn find_picture_checks_for_test(directory: &std::path::Path) {
        let found = "PRAGMA legacy_alter_table = ON;
                     ALTER TABLE lost_picture_check RENAME TO import_candidate_picture_check;";
        Self::plant_in_picture_checks_for_test(directory, found).await;
    }
}
