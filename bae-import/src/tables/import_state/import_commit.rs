//! An import's commit: the release's rows, written by db's row writers in
//! the one transaction that also reads the candidate the import commits, so
//! the commit and the check that it still describes the prepared candidate
//! are one.

use super::*;
use bae_records::records::artist_resolution::{relink, relink_album_artists, relink_track_artists};
use bae_records::records::file_writes::{
    insert_audio_format_row, insert_audio_segment_row, insert_carved_track_row,
    insert_release_file_row, insert_scrub_points_row,
};
use bae_records::records::image_writes::{
    insert_embedded_picture_rows, insert_preview_row, keep_artist_picture_row, stage_cover,
    stage_embedded_picture, stage_preview, upsert_cover_row,
};
use bae_records::records::label_resolution::pressing_write;
use bae_records::records::work_writes::{
    insert_release_artist_role_row, insert_track_artist_role_row, insert_track_work_row,
    insert_work_artist_row, insert_work_part_row, insert_work_row,
};
use bae_records::records::write::{
    insert_release_medium_row, insert_release_row, insert_track_artist_row, insert_track_row,
    replace_album_artists, upsert_album_row, write_release_records,
};
use bae_records::GonePicked;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::BTreeSet;

/// Why an import's commit was refused. Nothing of it was written; the person
/// may ask for the import again.
#[derive(Debug, thiserror::Error)]
pub enum ImportCommitRefusal {
    /// Writing the release's rows was refused as any write that decides which
    /// library artists and labels it names is.
    #[error(transparent)]
    Write(#[from] IdentityRefusal),
    /// The library's artists changed between preparing the commit and
    /// writing it in a way that makes what was prepared for them wrong: the
    /// import fetched pictures for artists that are no longer new, or not for
    /// ones that now are. Importing again fetches against the library as it
    /// now stands.
    #[error("the library's artists changed while this import was being written; import it again")]
    LibraryChanged,
    /// Another import of the same files landed first: this device already
    /// holds `release_id` for the folder hash, and one hash is one release
    /// here.
    #[error("this device already imported these files, as release {release_id}")]
    FilesAlreadyImported { release_id: String },
    /// The candidate is not the one the import was prepared from.
    #[error(transparent)]
    CandidateMoved(#[from] crate::service::CandidateMoved),
    /// The existing album the release files under was deleted after the
    /// import was prepared, since a later write took its last release. The
    /// person picks another album, or New album.
    #[error(
        "the album {album_id} this import files under was deleted; pick another album or New album"
    )]
    AlbumGone { album_id: String },
}

/// Why an import's commit did not land.
pub type ImportCommitError = WriteError<ImportCommitRefusal>;

impl From<crate::service::CandidateMoved> for ImportCommitError {
    fn from(moved: crate::service::CandidateMoved) -> Self {
        Self::Refused(moved.into())
    }
}

/// A write of the release's rows that decides which library artists and
/// labels it names, ended as the commit ends.
fn commit_error(error: IdentityWriteError) -> ImportCommitError {
    error.map_refusal(ImportCommitRefusal::Write)
}

/// Refuse the import unless the candidate is still exactly what the import
/// was prepared from. The rows are read here; what must match is
/// [`ImportExpectation::verify`](crate::service::ImportExpectation::verify)'s
/// to say.
fn require_import_commit_guard(
    sql: &WriteContext<'_>,
    guard: &ImportCommitGuard,
) -> Result<(), ImportCommitError> {
    match guard {
        ImportCommitGuard::Candidate { candidate_key, source, expectation, import_id: _ } => {
            let current = load_committing_candidate(sql, candidate_key, expectation)?;
            Ok(expectation.verify(candidate_key, source, current.as_ref())?)
        }
    }
}

coven::read!(
    writer AlbumHeld(album_id: String) { held: bool },
    r#"
    SELECT EXISTS (
        SELECT 1
        FROM @bae_records::records::browse_fragments::AlbumRecord AS album
        WHERE album.album_id = :album_id
    ) AS held
"#
);

/// Whether the library holds the album `album_id`, read inside the commit's
/// own write, so no write that adds or deletes the album can land between
/// this read and the release's rows.
fn album_held_on(sql: &WriteContext<'_>, album_id: &str) -> Result<bool, DbError> {
    Ok(bae_store::statement_row(sql, &AlbumHeldParams { album_id: album_id.to_owned() })?.held)
}

/// Refuse the import unless the existing album its release files under is
/// still in the library.
fn require_album_on(sql: &WriteContext<'_>, album_id: &str) -> Result<(), ImportCommitError> {
    if album_held_on(sql, album_id)? {
        Ok(())
    } else {
        Err(WriteError::Refused(ImportCommitRefusal::AlbumGone { album_id: album_id.to_string() }))
    }
}

/// A new album an import writes for its release, under its own id until the
/// commit decides which id it takes.
#[derive(Clone, Copy)]
pub(crate) struct NewAlbum<'a> {
    pub row: &'a DbAlbum,
    /// Whether the person picked New album, rather than leaving the album to
    /// the release's records.
    pub picked_new: bool,
}

/// The id a new album takes, decided inside the commit against the library
/// as it stands: a release group is one album, so a new album takes the id
/// derived from the group its records name. A New album the person picked
/// keeps its own id when the library already holds the group's album, even
/// one an import of the group committed after this import was prepared.
fn new_album_id_on(
    sql: &WriteContext<'_>,
    album: &DbAlbum,
    picked_new: bool,
    records: &[bae_catalogs::records::ReleaseRecord],
) -> Result<String, DbError> {
    Ok(match bae_records::identity::album_id_for_records(records) {
        Some(group_album_id) if !(picked_new && album_held_on(sql, &group_album_id)?) => {
            group_album_id
        }
        _ => album.id.clone(),
    })
}

/// End the import attempt the commit is, inside it: the release landing
/// answers the failure an earlier attempt left, and ends the import's claim
/// on the candidate, so no read sees the release beside the import still
/// going or the import gone without its release. That failure stands until
/// this write — an attempt that never commits, cancelled or failing with a
/// failure of its own, leaves it as it found it or replaces it.
fn end_import_attempt_of_commit(
    sql: &WriteContext<'_>,
    guard: &ImportCommitGuard,
) -> Result<(), DbError> {
    match guard {
        ImportCommitGuard::Candidate { candidate_key, expectation, import_id, .. } => {
            super::delete_failure_on(sql, &expectation.candidate.content_hash)?;
            // The committing import holds its claim: a cancel no longer
            // reaches an import writing its release.
            let ended = super::move_import_on(sql, candidate_key, import_id, None)?;
            assert!(ended, "the committing import {import_id} does not own {candidate_key}");
            Ok(())
        }
    }
}

/// Record, inside the commit, the folder hash of the files this device
/// imported the release from: what places the folder in Done, wherever it is
/// moved. One hash is one release on this device. The import was refused when
/// asked for if this device already held the hash; an import of the same files
/// that landed in between leaves the hash taken, and the unique hash refuses
/// this commit whole as [`ImportCommitRefusal::FilesAlreadyImported`].
fn record_import_origin_on(
    sql: &WriteContext<'_>,
    guard: &ImportCommitGuard,
    release_id: &str,
) -> Result<(), ImportCommitError> {
    match guard {
        ImportCommitGuard::Candidate { expectation, .. } => {
            use crate::tables::import_origin::{record_on, OriginRecord};
            match record_on(sql, release_id, &expectation.candidate.content_hash)? {
                OriginRecord::Recorded => Ok(()),
                OriginRecord::Taken { release_id } => {
                    Err(WriteError::Refused(ImportCommitRefusal::FilesAlreadyImported {
                        release_id,
                    }))
                }
            }
        }
    }
}

/// Delete, inside the commit, what the candidate holds that nothing reads once
/// its release is in: the identify verdict (its releases and ledger go with
/// it), what the person let the lookups use, where the pane was, the artist
/// and label decisions this commit just resolved its credits and labels by,
/// the library album picked for it, and its draft with its source, its cover
/// and its link: the Done row and the imported folder's pane read the
/// library release. The clues stay, since the automation interface lists them
/// with the file each was read off, and so do the file decisions, which lay
/// its files out. A
/// commit that does not land deletes none of it, so a retry finds the
/// candidate as the failed attempt left it.
fn delete_what_the_import_spent_on(
    sql: &WriteContext<'_>,
    guard: &ImportCommitGuard,
) -> Result<(), DbError> {
    match guard {
        ImportCommitGuard::Candidate { expectation, .. } => {
            let content_hash = expectation.candidate.content_hash.as_str();
            delete_verdict(sql, content_hash)?;
            super::lookup_choice_rows::delete_lookup_choices(sql, content_hash)?;
            super::pane_failure_rows::delete_pane_failure(sql, content_hash)?;
            super::album_pick_rows::delete_album_pick(sql, content_hash)?;
            super::pane_rows::delete_draft(sql, content_hash)?;
            // The cover takes its copies and its fetched bytes.
            super::cover_rows::delete_cover(sql, content_hash)?;
            super::release_link_rows::store_release_link(sql, content_hash, None)
        }
    }
}

/// The stored candidate as a library import finds it at commit time: what
/// the scan lists at the key, and the revisions its preparation is at.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CommittingCandidate {
    pub actionable: bool,
    pub source: crate::release_candidate::CandidateSource,
    pub content_hash: String,
    pub file_edit_revision: u64,
    /// The state row's file and metadata revisions, or `None` when no row
    /// is stored under the content hash the import was prepared from.
    pub prepared_revisions: Option<(u64, u64)>,
    pub file_tag_snapshot: Option<crate::file_tag_snapshot::FileTagSnapshot>,
}

coven::read!(
    writer CandidateRevisions(content_hash: String),
    r#"
    SELECT state.edit_revision, state.metadata_revision
    FROM import_candidate_state AS state
    WHERE state.content_hash = :content_hash
"#
);

/// The stored candidate at `candidate_key` as the commit sees it, or `None`
/// when the scan no longer lists one there.
fn load_committing_candidate(
    sql: &WriteContext<'_>,
    candidate_key: &crate::CandidateKey,
    expectation: &crate::service::ImportExpectation,
) -> Result<Option<CommittingCandidate>, DbError> {
    let Some(stored) = super::folder_scans::load_candidate_file_tag_snapshot(sql, candidate_key)?
    else {
        return Ok(None);
    };
    let actionable = stored.entry.actionable();
    let candidate = stored.entry.candidate;
    let revisions = bae_store::statement_optional(
        sql,
        &CandidateRevisionsParams { content_hash: expectation.candidate.content_hash.clone() },
    )?
    .map(|state| (state.edit_revision, state.metadata_revision));
    let prepared_revisions = revisions
        .map(|(edit, metadata)| {
            Ok::<_, DbError>((
                to_u64(edit, "import_candidate_state.edit_revision")?,
                to_u64(metadata, "import_candidate_state.metadata_revision")?,
            ))
        })
        .transpose()?;
    Ok(Some(CommittingCandidate {
        actionable,
        source: candidate.source(),
        content_hash: candidate.files.content_hash(),
        file_edit_revision: candidate.file_edit_revision,
        prepared_revisions,
        file_tag_snapshot: stored.snapshot,
    }))
}

/// The exact candidate state a library import transaction is allowed to
/// consume. The final write checks this inside the transaction before writing
/// any library row.
#[derive(Debug, Clone)]
pub(crate) enum ImportCommitGuard {
    Candidate {
        candidate_key: crate::CandidateKey,
        source: crate::release_candidate::CandidateSource,
        expectation: crate::service::ImportExpectation,
        /// The import committing, whose claim on the candidate the commit
        /// ends with the release.
        import_id: String,
    },
}

/// The row lists an import commit writes around its release — the artist, work,
/// role, audio-format, and record rows that hang off it.
///
/// One group rather than thirteen parameters: each is a plain list the caller
/// either has or does not, and `Default` is every one of them empty, so a
/// caller names only the lists it actually fills.
///
/// Every artist link here — `album_artists`, `track_artists`, the role rows and `work_artists` — names its artist by the
/// id of one of `artists.credits`. The commit resolves those credits to
/// library artists inside its own transaction and writes each link to the
/// artist its credit resolved to.
#[derive(Default)]
pub(crate) struct ImportRows<'a> {
    pub mediums: &'a [DbReleaseMedium],
    pub track_artists: &'a [DbTrackArtist],
    pub album_artists: &'a [DbAlbumArtist],
    pub works: &'a [DbWork],
    pub work_artists: &'a [DbWorkArtist],
    pub work_parts: &'a [DbWorkPart],
    pub track_works: &'a [DbTrackWork],
    pub release_artist_roles: &'a [DbReleaseArtistRole],
    pub track_artist_roles: &'a [DbTrackArtistRole],
    pub artists: bae_records::ArtistCredits<'a>,
    pub audio_formats: &'a [DbAudioFormat],
    pub audio_segments: &'a [DbAudioSegment],
    pub scrub_points: &'a [DbScrubPoints],
    pub records: &'a [bae_catalogs::records::ReleaseRecord],
    /// The folder's audio the release leaves out, by path, which it has no
    /// file of.
    pub left_out_audio: &'a [String],
}

/// The sheet that carves each carved track of an import, each sheet named by
/// its path in the folder, and the sheet's `FILE` line the track is under.
struct Carving {
    tracks: Vec<CarvedTrack>,
}

/// One carved track of a [`Carving`].
struct CarvedTrack {
    track_id: String,
    /// The sheet's path in the folder.
    sheet: String,
    file_reference: String,
}

impl Carving {
    /// The carving of `tracks`, read from the sheet each CUE-backed track
    /// plays a slice of. The import built each track's audio from the
    /// sheet's playable track it names, so a track naming none is a bug, and
    /// `of` fails the commit.
    fn of(tracks: &[crate::TrackFile]) -> Result<Self, DbError> {
        let mut carved = Vec::new();
        for track in tracks {
            let crate::TrackAudio::CueBacked { cue_pair, cue_index } = &track.audio else {
                continue;
            };
            let cue_track =
                cue_pair.cue_sheet.playable_tracks().nth(*cue_index).ok_or_else(|| {
                    DbError::unreadable("the CUE track a carved track plays", cue_index)
                })?;
            carved.push(CarvedTrack {
                track_id: track.db_track.id.clone(),
                sheet: cue_pair.sheet_id.clone(),
                file_reference: cue_track.file_reference.clone(),
            });
        }
        Ok(Self { tracks: carved })
    }

    /// Write the carving as rows over the release's files `file_ids` (each
    /// path with the id of its `release_files` row), after the tracks and
    /// the files. The release holds every file the import read, so a sheet
    /// whose path names none of them is a damaged state, and `store_on`
    /// fails the commit.
    fn store_on(
        &self,
        sql: &WriteContext<'_>,
        file_ids: &HashMap<&str, &str>,
    ) -> Result<(), DbError> {
        for track in &self.tracks {
            let sheet_file_id = file_ids.get(track.sheet.as_str()).copied().ok_or_else(|| {
                DbError::unreadable("the sheet that carves a track", &track.sheet)
            })?;
            insert_carved_track_row(sql, &track.track_id, sheet_file_id, &track.file_reference)?;
        }
        Ok(())
    }
}

/// Pictures for the new artists an import expects to create. Their bytes are
/// staged before the transaction's SQL runs, so they are prepared against a
/// read of the library just before it; the transaction resolves the credits
/// again and refuses to commit if the new artists it would create are not
/// exactly `expected_new_artists` — a picture is never left without its
/// artist, and no new artist misses the picture prepared for it.
#[derive(Default, Clone, Copy)]
pub(crate) struct NewArtistImages<'a> {
    pub expected_new_artists: &'a [String],
    pub images: &'a [(&'a bae_records::DbArtistImage, &'a [u8])],
}

impl ImportTables {
    /// Finalize an import in one transaction. Nothing of it is in the DB yet except
    /// the import record — every row below lands together or not at all.
    /// Returns the id of the album the release files under.
    pub(crate) async fn finalize_import_atomic(
        &self,
        ids: &dyn coven::IdSource,
        guard: ImportCommitGuard,
        // `None` when the album is an existing one, already in the DB, which
        // `release` names.
        album: Option<NewAlbum<'_>>,
        release: &DbRelease,
        tracks_to_files: &[crate::TrackFile],
        rows: ImportRows<'_>,
        files: Vec<crate::service::PreparedImportFile>,
        cover: Option<&bae_records::NewCover>,
        previews: &[bae_records::NewReleasePreview],
        embedded_pictures: &[bae_records::NewEmbeddedPicture],
        artist_images: NewArtistImages<'_>,
    ) -> Result<String, ImportCommitError> {
        let album = album.map(|album| (album.row.clone(), album.picked_new));
        let mut release = release.clone();
        let tracks: Vec<DbTrack> = tracks_to_files.iter().map(|tf| tf.db_track.clone()).collect();
        let carving = Carving::of(tracks_to_files)?;
        let mediums = rows.mediums.to_vec();
        let track_artists = rows.track_artists.to_vec();
        let album_artists = rows.album_artists.to_vec();
        let works = rows.works.to_vec();
        let work_artists = rows.work_artists.to_vec();
        let work_parts = rows.work_parts.to_vec();
        let track_works = rows.track_works.to_vec();
        let release_artist_roles = rows.release_artist_roles.to_vec();
        let track_artist_roles = rows.track_artist_roles.to_vec();
        let artist_credits = rows.artists.credits.to_vec();
        let picked_artists = rows.artists.picked.to_vec();
        let expected_new_artists: BTreeSet<String> =
            artist_images.expected_new_artists.iter().cloned().collect();
        let audio_formats = rows.audio_formats.to_vec();
        let audio_segments = rows.audio_segments.to_vec();
        let scrub_points = rows.scrub_points.to_vec();
        let cover = cover.cloned();
        let previews = previews.to_vec();
        let embedded_pictures = embedded_pictures.to_vec();
        let artist_images: Vec<(bae_records::DbArtistImage, Vec<u8>)> = artist_images
            .images
            .iter()
            .map(|(image, bytes)| ((*image).clone(), (*bytes).to_vec()))
            .collect();
        let artist_picture_ids: Vec<String> =
            artist_images.iter().map(|_| ids.new_id().to_string()).collect();
        // The cover's copies and each artist image's bytes are staged as coven
        // files, which the rows then reference.
        let cover_to_stage = cover.clone();
        let previews_to_stage = previews.clone();
        let embedded_to_stage = embedded_pictures.clone();
        let artist_images_to_stage: Vec<Vec<u8>> =
            artist_images.iter().map(|(_, bytes)| bytes.clone()).collect();
        // Each original is staged as a coven file, on this device only or for
        // the cloud as its place says, which its row references.
        let (rows_to_insert, originals): (Vec<NewReleaseFile>, Vec<_>) = files
            .into_iter()
            .map(|prepared| (prepared.row, (prepared.original, prepared.place)))
            .unzip();
        let records = rows.records.to_vec();
        let left_out_audio = rows.left_out_audio.to_vec();
        let ImportCommitGuard::Candidate { expectation, .. } = &guard;
        let content_hash = expectation.candidate.content_hash.clone();
        let now_dt = self.store.now_utc();
        let now = now_dt.to_rfc3339();
        let pressing = bae_records::PressingParts::new(ids, now_dt, &release.pressing);
        self.store
            .write_staged(
                move |w| {
                    let staged_cover = cover_to_stage.as_ref().map(|cover| stage_cover(w, cover));
                    let artist_files = artist_images_to_stage
                        .into_iter()
                        .map(|bytes| {
                            w.put_file(
                                bae_records::synced::ARTIST_IMAGES_NAMESPACE,
                                bytes,
                                coven::Place::Cloud,
                            )
                        })
                        .collect::<Vec<coven::FileId>>();
                    let preview_files = previews_to_stage
                        .iter()
                        .map(|preview| stage_preview(w, preview))
                        .collect::<Vec<coven::FileId>>();
                    let embedded_files = embedded_to_stage
                        .iter()
                        .map(|picture| stage_embedded_picture(w, picture))
                        .collect::<Vec<_>>();
                    Ok((staged_cover, artist_files, preview_files, embedded_files))
                },
                move |sql, (staged_cover, artist_file_ids, preview_file_ids, embedded_files)| {
                    let original_file_ids = originals
                        .into_iter()
                        .map(|(original, place)| {
                            sql.put_user_file(
                                bae_records::synced::RELEASE_FILES_NAMESPACE,
                                original,
                                place,
                            )
                        })
                        .collect::<Result<Vec<coven::FileId>, _>>()?;
                    let tx = &sql;
                    require_import_commit_guard(tx, &guard)?;
                    // A new album is written below, under the id decided
                    // here; an existing one must still be there.
                    let album = match album {
                        None => {
                            require_album_on(tx, &release.album_id)?;
                            None
                        }
                        Some((mut album, picked_new)) => {
                            album.id = new_album_id_on(tx, &album, picked_new, &records)?;
                            release.album_id = album.id.clone();
                            Some(album)
                        }
                    };
                    end_import_attempt_of_commit(tx, &guard)?;

                    // Every credit is decided here, against the library as it
                    // stands inside this transaction, so an artist another
                    // import committed a moment ago is the one this import
                    // links to. New artists go in and linked ones are filled in
                    // before the links below point at them.
                    let credits =
                        ArtistCredits { credits: &artist_credits, picked: &picked_artists };
                    let resolved =
                        credits.resolve_on(tx, GonePicked::Refuse).map_err(commit_error)?;
                    let inserted: BTreeSet<String> =
                        resolved.inserts.iter().map(|artist| artist.id.clone()).collect();
                    if inserted != expected_new_artists {
                        return Err(WriteError::Refused(ImportCommitRefusal::LibraryChanged));
                    }
                    resolved.write_on(tx)?;
                    let artist_ids = resolved.id_map(&artist_credits);
                    let mut album_artists = relink_album_artists(&album_artists, &artist_ids);
                    for album_artist in &mut album_artists {
                        album_artist.album_id = release.album_id.clone();
                    }
                    let track_artists = relink_track_artists(&track_artists, &artist_ids);
                    let release_artist_roles =
                        relink(&release_artist_roles, &artist_ids, "release artist role", |role| {
                            &mut role.artist_id
                        });
                    let track_artist_roles =
                        relink(&track_artist_roles, &artist_ids, "track artist role", |role| {
                            &mut role.artist_id
                        });
                    let work_artists = relink(&work_artists, &artist_ids, "work artist", |link| {
                        &mut link.artist_id
                    });

                    // A new album that takes its release group's id with no
                    // New album pick can be here already, written by an
                    // import of the group that committed since this one was
                    // prepared: the import writes it whole either way.
                    if let Some(album) = &album {
                        upsert_album_row(tx, album)?;
                        replace_album_artists(tx, &album.id, &album_artists, &now)?;
                    }

                    insert_release_row(tx, &release, &pressing_write(&pressing))
                        .map_err(commit_error)?;
                    record_import_origin_on(tx, &guard, &release.id)?;
                    // The credits are resolved above, so the artist decisions
                    // this deletes have been read.
                    delete_what_the_import_spent_on(tx, &guard)?;

                    // One row per catalog that describes the release, empty when
                    // none does. The records are uniquely keyed on
                    // `(release_id, catalog)`, so a release never carries two
                    // rows for one catalog.
                    write_release_records(tx, &release.id, &records)?;

                    // Works are globally identified; they go in before their links.
                    for work in &works {
                        insert_work_row(tx, work)?;
                    }

                    for work_artist in &work_artists {
                        insert_work_artist_row(tx, work_artist)?;
                    }

                    for work_part in &work_parts {
                        insert_work_part_row(tx, work_part)?;
                    }

                    for role in &release_artist_roles {
                        insert_release_artist_role_row(tx, role)?;
                    }

                    for medium in &mediums {
                        insert_release_medium_row(tx, medium)?;
                    }

                    // The tracks came out of `tracks_to_files`; their `duration_ms`
                    // was set from the audio each is bound to: its CUE slice or its
                    // whole file.
                    for track in &tracks {
                        insert_track_row(tx, track)?;
                    }

                    for ta in &track_artists {
                        insert_track_artist_row(tx, ta)?;
                    }

                    for track_work in &track_works {
                        insert_track_work_row(tx, track_work)?;
                    }

                    for role in &track_artist_roles {
                        insert_track_artist_role_row(tx, role)?;
                    }

                    for (row, file) in rows_to_insert.iter().zip(original_file_ids) {
                        insert_release_file_row(tx, row, file).map_err(commit_error)?;
                    }
                    for (preview, file) in previews.iter().zip(&preview_file_ids) {
                        insert_preview_row(tx, preview, file)?;
                    }
                    for (picture, staged) in embedded_pictures.iter().zip(&embedded_files) {
                        insert_embedded_picture_rows(tx, picture, staged)?;
                    }

                    // The commit copies the person's decisions about the
                    // folder's CUE sheets (the audio of each `FILE` line, the
                    // disc of each sheet) to the release, so a later
                    // identification of the release reads them. The
                    // candidate's decision rows still exist here, because
                    // `delete_what_the_import_spent_on` keeps them, at the
                    // revision the guard checked.
                    let decided = super::file_decision_rows::load_candidate_file_edits_on(
                        tx,
                        &content_hash,
                    )?()?;
                    let file_ids: HashMap<&str, &str> = rows_to_insert
                        .iter()
                        .map(|row| (row.original_filename.as_str(), row.id.as_str()))
                        .collect();
                    crate::tables::release_sheet_decisions::store_on(
                        tx,
                        &decided,
                        &file_ids,
                        &left_out_audio,
                    )?;
                    // What the import worked out and showed about the sheets
                    // that carve its tracks, which the release editor reads.
                    carving.store_on(tx, &file_ids)?;

                    for af in &audio_formats {
                        insert_audio_format_row(tx, af)?;
                    }
                    for segment in &audio_segments {
                        insert_audio_segment_row(tx, segment)?;
                    }
                    for points in &scrub_points {
                        insert_scrub_points_row(tx, points)?;
                    }

                    if let (Some(cover), Some(staged)) = (&cover, &staged_cover) {
                        upsert_cover_row(tx, cover, staged)?;
                    }
                    for (((image, _), file), picture_id) in
                        artist_images.iter().zip(&artist_file_ids).zip(&artist_picture_ids)
                    {
                        keep_artist_picture_row(tx, picture_id, image, file)?;
                    }

                    Ok(release.album_id)
                },
            )
            .await
    }
}

impl ImportTables {
    /// Resolve `credits` against the library as it stands, without writing:
    /// what an import committing them now would link and create.
    pub(crate) async fn resolve_artists(
        &self,
        credits: &[DbArtist],
        picked: &[String],
    ) -> Result<
        bae_records::records::artist_resolution::ResolvedArtists,
        bae_records::IdentityWriteError,
    > {
        let (credits, picked) = (credits.to_vec(), picked.to_vec());
        self.store
            .read_coven(move |sql| {
                ArtistCredits { credits: &credits, picked: &picked }
                    .resolve_on(&sql, GonePicked::Refuse)
            })
            .await
    }
}

#[cfg(test)]
#[path = "import_commit_tests.rs"]
mod tests;
