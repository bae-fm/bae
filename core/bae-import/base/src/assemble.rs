//! The one place an import's library rows are built: from the candidate's
//! draft, as it stands.
//!
//! The draft holds every value the import writes — the album, the pressing,
//! each track's title, credits, place, roles and works, and the release's own
//! roles — so the rows are built from it alone; no source is read again.
//! Artists stay credits here: each credit becomes a row of its own, and the
//! commit resolves every one to a library artist inside the transaction that
//! writes the release, where two credits naming one artist become one.

use crate::{
    AudioFile, CandidateDraft, ImportError, PersonAssignment, ReleaseDraft, TrackBinding,
    TrackPersonAssignments,
};
use bae_catalogs::catalog::Catalog;
use bae_records::{
    DbAlbum, DbAlbumPerson, DbPerson, DbRelease, DbReleasePersonRole, DbTrackPerson,
    DbTrackPersonRole, DbTrackWork, DbWork, DbWorkPart, DbWorkPerson, ReleaseRows, WorkGraphRows,
};
use coven::{Clock, IdSource};
use std::collections::{HashMap, HashSet};
use time::UtcDateTime;

/// The rows one import writes, before its artists are resolved and its
/// tracks bound to their audio.
pub struct AssembledRelease<Binding = AudioFile> {
    pub parsed: ReleaseRows,
    /// What each track is bound to, in the order of `parsed.tracks`.
    pub bindings: Vec<Binding>,
    /// The artist rows that are library artists a person picked; the commit
    /// links them as they are.
    pub picked: HashSet<String>,
}

/// The rows `draft` makes. The draft's form must shape: a titled album with an
/// artist, and a year that reads as one. Works are MusicBrainz's, so their
/// rows state it as their source. An album credited to the various-artists
/// artist alone is a compilation.
pub fn assemble_release(
    draft: &CandidateDraft,
    clock: &dyn Clock,
    ids: &dyn IdSource,
) -> Result<AssembledRelease, ImportError> {
    let keys = RowKeys {
        album_id: ids.new_id().to_string(),
        release_id: ids.new_id().to_string(),
        track_id: &|_: &AudioFile| ids.new_id().to_string(),
    };
    assemble_rows(draft, &keys, clock, ids)
}

/// The ids the rows a draft makes are written under: fresh ones for an
/// import, a library release's own for its edit.
pub struct RowKeys<'a, Binding> {
    pub album_id: String,
    pub release_id: String,
    /// The id of the track row a draft track bound to this makes.
    pub track_id: &'a dyn Fn(&Binding) -> String,
}

/// The rows `draft` makes under `keys`; see `assemble_release`.
pub fn assemble_rows<Binding: TrackBinding>(
    draft: &ReleaseDraft<Binding>,
    keys: &RowKeys<'_, Binding>,
    clock: &dyn Clock,
    ids: &dyn IdSource,
) -> Result<AssembledRelease<Binding>, ImportError> {
    let edit = draft.release_edit().shape()?;
    let now = bae_store::utc_now(clock);
    let mut artists = PersonRows::new(ids, now);

    let album_person_ids: Vec<String> = edit
        .metadata
        .album_person_assignments
        .iter()
        .map(|credited| artists.assigned(&credited.artist))
        .collect();
    if album_person_ids.is_empty() {
        return Err(crate::EditValidationError::NoAlbumPerson.into());
    }
    let album = DbAlbum {
        id: keys.album_id.clone(),
        title: edit.metadata.album_title.clone(),
        year: edit.metadata.album_year,
        is_compilation: PersonAssignment::credit_a_compilation(
            &edit.metadata.album_person_assignments,
        ),
        created_at: now,
    };
    let album_people = album_person_ids
        .iter()
        .zip(&edit.metadata.album_person_assignments)
        .zip(0..)
        .map(|((person_id, credited), position)| DbAlbumPerson {
            credit: credited.artist.link_credit(),
            join_phrase: credited.join.clone(),
            ..DbAlbumPerson::new(ids, &album.id, person_id, position, now)
        })
        .collect();

    let release = DbRelease {
        id: keys.release_id.clone(),
        album_id: album.id.clone(),
        release_name: None,
        pressing: edit.pressing(),
        // The folder's name and hash are the candidate's, and the loudness is
        // measured from the audio; `run_import` stamps them on.
        source_folder_name: None,
        // No value of a draft says which catalog gave it: the import and the
        // editor's save set the page their draft was read with.
        discogs_page: None,
        album_loudness_lufs: None,
        album_peak_linear: None,
        created_at: now,
    };

    let release_person_roles = draft
        .release_roles
        .iter()
        .enumerate()
        .map(|(position, role)| {
            DbReleasePersonRole::new(
                &release.id,
                &artists.credited(&role.artist),
                position as i32,
                role.source,
                role.role.clone(),
                printed_name(&role.artist),
                ids.new_id().to_string(),
                now,
            )
        })
        .collect();

    let works = work_rows(draft, &mut artists, now);

    let mediums: Vec<bae_records::DbReleaseMedium> = draft
        .mediums
        .iter()
        .enumerate()
        .map(|(index, medium)| {
            bae_records::DbReleaseMedium::new(
                ids,
                &release.id,
                bae_types::mediums::medium_position(index),
                *medium,
                now,
            )
        })
        .collect();

    let mut tracks = Vec::with_capacity(draft.tracks.len());
    let mut bindings = Vec::with_capacity(draft.tracks.len());
    let mut track_people = Vec::new();
    let mut track_person_roles = Vec::new();
    let mut track_works = Vec::new();
    for (track, shaped) in draft.tracks.iter().zip(&edit.metadata.tracks) {
        let row = bae_records::TrackRow {
            id: (keys.track_id)(&track.edit.file),
            release_id: release.id.clone(),
            title: shaped.title.clone(),
            medium_id: mediums
                .get(track.place.medium_index())
                .ok_or_else(|| ImportError::Internal {
                    detail: format!(
                        "draft track {} sits on medium {}, which the draft does not hold",
                        track.edit.id, track.place.medium
                    ),
                })?
                .id
                .clone(),
            side: track.place.side,
            track_number: track.place.number,
            stated_length_ms: track.stated_length_ms,
            created_at: now,
        };
        if let TrackPersonAssignments::Explicit(assignments) = &shaped.person_assignments {
            for (credited, position) in assignments.iter().zip(0..) {
                track_people.push(DbTrackPerson {
                    credit: credited.artist.link_credit(),
                    join_phrase: credited.join.clone(),
                    ..DbTrackPerson::new(
                        ids,
                        &row.id,
                        &artists.assigned(&credited.artist),
                        position,
                        now,
                    )
                });
            }
        }
        for (position, role) in track.roles.iter().enumerate() {
            track_person_roles.push(DbTrackPersonRole::new(
                &row.id,
                &artists.credited(&role.artist),
                position as i32,
                role.source,
                role.role.clone(),
                printed_name(&role.artist),
                ids.new_id().to_string(),
                now,
            ));
        }
        for (position, work) in track.works.iter().enumerate() {
            let work_id = works.ids.get(work).ok_or_else(|| ImportError::Internal {
                detail: format!(
                    "draft track {} performs work {work}, which the draft does not hold",
                    track.edit.id
                ),
            })?;
            track_works.push(DbTrackWork::new(
                &row.id,
                work_id,
                position as i32,
                Catalog::MusicBrainz,
                ids.new_id().to_string(),
                now,
            ));
        }
        tracks.push(row);
        bindings.push(track.edit.file.clone());
    }

    let PersonRows { rows: person_rows, picked, .. } = artists;
    Ok(AssembledRelease {
        parsed: ReleaseRows {
            album,
            release,
            mediums,
            tracks,
            artists: person_rows,
            album_people,
            track_people,
            work_graph: WorkGraphRows {
                works: works.works,
                work_people: works.work_people,
                work_parts: works.work_parts,
                track_works,
            },
            release_person_roles,
            track_person_roles,
        },
        bindings,
        picked,
    })
}

/// The name a role or composer credit prints; the write keeps it only where
/// it is not the resolved artist's own.
fn printed_name(
    credit: &bae_catalogs::credits::ArtistCredit,
) -> Option<bae_records::credits::OtherName> {
    Some(bae_records::credits::OtherName::of(credit.printed()))
}

/// The artist rows one import's links name: one per credit, and one per
/// picked library artist however often it is picked.
pub struct PersonRows<'a> {
    rows: Vec<DbPerson>,
    picked: HashSet<String>,
    ids: &'a dyn IdSource,
    now: UtcDateTime,
}

impl<'a> PersonRows<'a> {
    pub fn new(ids: &'a dyn IdSource, now: UtcDateTime) -> Self {
        Self { rows: Vec::new(), picked: HashSet::new(), ids, now }
    }

    /// The row an album or track artist assignment links.
    fn assigned(&mut self, assignment: &PersonAssignment) -> String {
        let row = assignment.write_row(self.ids, self.now);
        let id = row.id.clone();
        if matches!(assignment, PersonAssignment::Picked { .. }) && !self.picked.insert(id.clone())
        {
            return id;
        }
        self.rows.push(row);
        id
    }

    /// The row a role or a work credit links.
    fn credited(&mut self, credit: &bae_catalogs::credits::ArtistCredit) -> String {
        let row = bae_records::DbPerson::of_credit(credit, self.ids, self.now);
        let id = row.id.clone();
        self.rows.push(row);
        id
    }
}

/// The rows of the draft's works, and the row id of each by its MusicBrainz
/// id.
struct WorkRows {
    works: Vec<DbWork>,
    work_people: Vec<DbWorkPerson>,
    work_parts: Vec<DbWorkPart>,
    ids: HashMap<String, String>,
}

/// Each work's credits are numbered in the work's order, and each part in
/// its parent's: one credit or one part of one work is the same row on every
/// device that imports it.
fn work_rows<Binding>(
    draft: &ReleaseDraft<Binding>,
    artists: &mut PersonRows<'_>,
    now: UtcDateTime,
) -> WorkRows {
    let mut rows = WorkRows {
        works: Vec::with_capacity(draft.works.works.len()),
        work_people: Vec::new(),
        work_parts: Vec::new(),
        ids: HashMap::new(),
    };
    for work in &draft.works.works {
        let work_id = bae_records::identity::work_id(&work.musicbrainz_work_id);
        rows.ids.insert(work.musicbrainz_work_id.clone(), work_id.clone());
        for (position, credit) in work.credits.iter().enumerate() {
            rows.work_people.push(DbWorkPerson::new(
                &work_id,
                &artists.credited(&credit.artist),
                position as i32,
                Catalog::MusicBrainz,
                credit.role.clone(),
                printed_name(&credit.artist),
                now,
            ));
        }
        rows.works.push(DbWork {
            id: work_id,
            title: work.title.clone(),
            disambiguation: work.disambiguation.clone(),
            work_type: work.work_type.clone(),
            musicbrainz_work_id: work.musicbrainz_work_id.clone(),
            created_at: now,
        });
    }
    let mut parts_of: HashMap<&str, i32> = HashMap::new();
    for part in &draft.works.parts {
        let position = parts_of.entry(part.parent.as_str()).or_default();
        rows.work_parts.push(DbWorkPart::new(
            &bae_records::identity::work_id(&part.parent),
            &bae_records::identity::work_id(&part.child),
            *position,
            Catalog::MusicBrainz,
            now,
        ));
        *position += 1;
    }
    rows
}

#[cfg(test)]
#[path = "assemble_tests.rs"]
pub mod tests;
