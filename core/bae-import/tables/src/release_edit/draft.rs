//! What a release editor's reads take of the form it holds, bound to their
//! statements as JSON: the form's album artists, the album a save files the
//! release under, and the release's tracks on the mediums that the catalog the
//! person applied gives them or else on the release's own, each beside the
//! form row that edits it with its picked artists as the library holds them.

use super::super::layout_bindings::{json, mediums_json, moves_json, places_json};
use super::form_assignments::assignment_rows;
use super::*;
use crate::draft_rows::{assignment_kind_column, assignments_of, decoded};
use bae_import_base::AlbumPick;
use bae_import_base::RawTrackEdit;
use bae_import_base::TrackPersonAssignments;
use bae_records::records::layout::{LayoutBasis, LibraryLayout};

/// One form track as `:form_tracks` binds it.
#[derive(serde::Serialize)]
struct FormTrackJson<'a> {
    id: &'a str,
    title: &'a str,
    kind: &'static str,
}

/// The form as the draft's reads bind it: the release, whether the person
/// applied values, and each list as a JSON array.
pub struct FormParams {
    pub(super) release: String,
    /// Whether the form links the release to records of its own, an
    /// apply's or none, in place of the release's.
    pub(super) relinked: bool,
    /// Whether the form links the release to records of its own, an
    /// apply's or none, in place of the release's, and those name any, so
    /// they name the album a save files the release under.
    pub(super) linked: bool,
    pub(super) album_people: String,
    pub(super) track_people: String,
    /// The form's tracks, as [`FormDraftTrackRows`] binds them.
    pub(super) form_tracks: String,
    pub(super) basis: LayoutBasis,
    /// The discs picked for CUE sheets, as the layout binds them.
    pub(super) moves: String,
    /// What the form does to the release's CUE sheets and tracks, as the
    /// sheet files' and the layout's reads bind it.
    pub(super) edits: String,
    pub(super) records: String,
    pub(super) pick_kind: &'static str,
    pub(super) pick_album: Option<String>,
}

impl FormParams {
    pub fn of(form: &ReleaseEditForm) -> Result<Self, DbError> {
        let edit = &form.edit;
        let album_people: Vec<_> = assignment_rows(None, &edit.album_person_assignments).collect();
        let track_people: Vec<_> = edit
            .tracks
            .iter()
            .flat_map(|track| {
                let own: &[bae_import_base::Credited] = match &track.person_assignments {
                    TrackPersonAssignments::AlbumPeople => &[],
                    TrackPersonAssignments::Explicit(assignments) => assignments,
                };
                assignment_rows(Some(track.id.as_str()), own)
            })
            .collect();
        let form_tracks: Vec<_> = edit
            .tracks
            .iter()
            .map(|track| FormTrackJson {
                id: &track.id,
                title: &track.title,
                kind: assignment_kind_column(&track.person_assignments),
            })
            .collect();
        let basis = match &form.applied {
            Some(applied) => LayoutBasis::Applied {
                mediums: mediums_json(&applied.draft, "a release editor's applied mediums")?,
                places: places_json(&applied.draft, "a release editor's applied track places")?,
            },
            None => LayoutBasis::Stored,
        };
        let (pick_kind, pick_album) = match &form.album_pick {
            AlbumPick::Records => ("records", None),
            AlbumPick::New => ("new", None),
            AlbumPick::Album { album_id } => ("album", Some(album_id.clone())),
        };
        Ok(Self {
            release: form.release_id.clone(),
            relinked: form.records.is_some(),
            linked: form.records.as_ref().is_some_and(|records| !records.is_empty()),
            album_people: json(&album_people, "a release editor's album artists")?,
            track_people: json(&track_people, "a release editor's track artists")?,
            form_tracks: json(&form_tracks, "a release editor's tracks")?,
            basis,
            moves: moves_json(
                form.sheet_places
                    .iter()
                    .filter_map(|(sheet, place)| place.side().map(|side| (sheet.as_str(), side))),
                "a release editor's picked sheet sides",
            )?,
            edits: form.sheet_edits().json()?,
            records: bae_records::records::release_records::records_json(
                form.records.as_deref().unwrap_or_default(),
            ),
            pick_kind,
            pick_album,
        })
    }

    /// What the layout reads of the form.
    pub(super) fn layout(&self) -> LibraryLayout {
        LibraryLayout {
            release_id: self.release.clone(),
            basis: self.basis.clone(),
            moves: self.moves.clone(),
            edits: self.edits.clone(),
        }
    }
}

// The album a save of the form files its release under: the library album
// the person picked while the library holds it, or the new album they picked;
// else, once an applied catalog linked the release to its records, the album
// they name (a new one where they name none the library holds); else, with
// the release's own records or none, the album the release is in. `kind` says
// which of those names it, and `album` is the library album it names.
coven::fragment!(
    FiledAlbum(
        release: String, pick_kind: String, pick_album: Option<String>, linked: bool,
        records: String
    ) { kind: String },
    r#"
    WITH picked AS (
        SELECT titled.*
        FROM @bae_records::records::fragments::AlbumTitle AS titled
        WHERE :pick_kind = 'album' AND titled.album_id = :pick_album),
    pick (kind, album_id) AS (
        SELECT 'new', NULL WHERE :pick_kind = 'new'
        UNION ALL
        SELECT 'album', picked.album_id FROM picked),
    filed AS (
        SELECT target.*
        FROM @bae_records::records::fragments::FiledByRecords(
            release: :release,
            records: (SELECT record.key, record.value ->> 0, record.value ->> 1,
                             record.value ->> 2, record.value ->> 3
                      FROM json_each(:records) AS record)) AS target),
    kept AS (
        SELECT held.*
        FROM @bae_records::records::fragments::ReleaseAlbum AS held
        WHERE held.release_id = :release),
    choice (kind, album_id) AS (
        SELECT pick.kind, pick.album_id FROM pick
        UNION ALL
        SELECT CASE WHEN filed.target_album_id IS NULL THEN 'none' ELSE 'named' END,
               filed.target_album_id
        FROM filed
        WHERE NOT EXISTS (SELECT 1 FROM pick) AND :linked
        UNION ALL
        SELECT 'named', kept.album_id FROM kept
        WHERE NOT EXISTS (SELECT 1 FROM pick) AND NOT :linked)
    SELECT choice.kind AS kind, album.*
    FROM choice
    LEFT JOIN @bae_records::records::fragments::LibraryAlbum AS album
           ON album.album_id = choice.album_id
"#
);

// The tracks of a form's release as the form lays them out
// ([`DraftEditorTrackRows`](bae_records::records::editor_tracks::DraftEditorTrackRows)),
// each with the row of the form that edits it as the JSON object `form` (NULL
// when the form holds no row for it) and whether the form's album names an
// artist (`names_artist`). `form` has the row's `own` artists where it has
// any: its assignments, with each picked artist as the library holds it, and
// how they stand to the library.
coven::fragment!(
    FormDraftTrackRows(
        release: String, applied: bool, mediums: String, places: String, moves: String,
        edits: String, album_people: String, track_people: String, form_tracks: String
    ) { form: Option<String>, names_artist: bool },
    r#"
    WITH fields AS (
        SELECT own.*
        FROM @crate::release_edit::person_fields::FormPersonFields(
            album_people: :album_people, track_people: :track_people) AS own
        WHERE own.part = 1),
    edited AS (
        SELECT row.value ->> 'id' AS id, row.value ->> 'title' AS title,
               row.value ->> 'kind' AS kind
        FROM json_each(:form_tracks) AS row)
    SELECT shown.*,
           CASE WHEN edited.id IS NOT NULL THEN json_object(
               'id', edited.id, 'title', edited.title, 'kind', edited.kind,
               'own', json(CASE WHEN fields.track_id IS NOT NULL THEN json_object(
                   'assignments', json(fields.assignments),
                   'standing', json(fields.field)) END)) END AS form,
           json_array_length(:album_people) > 0 AS names_artist
    FROM @bae_records::records::editor_tracks::DraftEditorTrackRows(
        release: :release, applied: :applied, mediums: :mediums, places: :places,
        moves: :moves, edits: :edits) AS shown
    LEFT JOIN edited ON edited.id = shown.row_id
    LEFT JOIN fields ON fields.track_id = shown.row_id
"#
);

/// One row of a form's draft tracks: a track the library holds, a track the
/// form's save adds, or a side no track sits on.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum DraftRow {
    Stored(DraftTrackRow),
    Added(bae_records::DbReleaseEditAdded),
    EmptySide(bae_types::mediums::TrackSide),
}

/// One track the library holds, as a form's draft read returns it: what the
/// library holds about the track, and the form row that edits it as JSON
/// (`None` when the form holds no row for the track).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct DraftTrackRow {
    track: bae_records::DbReleaseEditTrack,
    form: Option<String>,
}

/// The form row of a track as [`FormDraftTrackRows`] writes it.
#[derive(serde::Deserialize)]
pub struct FormTrackRow {
    id: String,
    title: String,
    kind: String,
    own: Option<OwnPeople>,
}

/// A form track's own artists as [`FormDraftTrackRows`] writes them: its
/// assignments as the library holds them, and how they stand to the library.
#[derive(serde::Deserialize)]
struct OwnPeople {
    assignments: serde_json::Value,
    standing: serde_json::Value,
}

impl FormTrackRow {
    /// The form row this track is, and how its own artists stand to the
    /// library (`None` when it has none of its own).
    pub fn decoded(self) -> Result<(RawTrackEdit, Option<bae_import_base::ArtistField>), DbError> {
        let person_assignments = match self.kind.as_str() {
            "album_people" => TrackPersonAssignments::AlbumPeople,
            "explicit" => TrackPersonAssignments::Explicit(match &self.own {
                Some(own) => assignments_of(&own.assignments.to_string(), "track artists")?,
                None => Vec::new(),
            }),
            other => return Err(DbError::unreadable("a form track's artist kind", other)),
        };
        let standing =
            self.own.map(|own| artist_field_of_json(&own.standing.to_string())).transpose()?;
        let edit = RawTrackEdit { id: self.id, title: self.title, person_assignments, file: None };
        Ok((edit, standing))
    }
}

/// A row of the form's tracks as [`FormDraftTrackRows`] gives it: a track of
/// the form's release in release order, or a track its save adds, on the
/// mediums and with the listed lengths the catalog the person applied gives
/// them or else the release's own, each track the library holds with the form
/// row that edits it.
pub(super) fn draft_row_of(row: FormDraftTrackRows) -> Result<DraftRow, DbError> {
    Ok(match bae_records::records::draft_release_edit_row_of(row.shown)? {
        bae_records::DbReleaseEditRow::Stored(track) => {
            DraftRow::Stored(DraftTrackRow { track: *track, form: row.form })
        }
        bae_records::DbReleaseEditRow::Added(added) => DraftRow::Added(added),
        bae_records::DbReleaseEditRow::EmptySide(side) => DraftRow::EmptySide(side),
    })
}

impl DraftTrackRow {
    /// The row of the editor's track table this track is. `unreadable` says
    /// what makes the track one the editor can't show.
    fn table_row(
        self,
        unreadable: &impl Fn(bae_import_base::ReleaseEditLoadError) -> DbError,
    ) -> Result<bae_import_base::types::ReleaseEditTrackRow, DbError> {
        let track_id = self.track.track.id.clone();
        let form = self.form.ok_or_else(|| {
            unreadable(bae_import_base::ReleaseEditLoadError::MissingFormRow { track_id })
        })?;
        let (edit, artists) = decoded::<FormTrackRow>(&form, "a track's form row")?.decoded()?;
        Ok(bae_import_base::types::ReleaseEditTrackRow {
            edit,
            context: bae_import_base::ReleaseEditTrackContext::of_track(self.track)
                .map_err(unreadable)?,
            audition: bae_import_base::TrackAudition::LibraryTrack,
            artists,
        })
    }
}

impl DraftRow {
    /// The entry of the editor's track table this row is.
    pub(super) fn table_row(
        self,
        unreadable: &impl Fn(bae_import_base::ReleaseEditLoadError) -> DbError,
    ) -> Result<bae_import_base::types::ReleaseEditTableRow, DbError> {
        let added = match self {
            Self::Stored(track) => {
                return track
                    .table_row(unreadable)
                    .map(bae_import_base::types::ReleaseEditTableRow::Track)
            }
            Self::Added(added) => added,
            Self::EmptySide(side) => {
                return Ok(bae_import_base::types::ReleaseEditTableRow::EmptySide(side))
            }
        };
        let title = bae_import_base::types::added_track_title(&added.file);
        Ok(bae_import_base::types::ReleaseEditTableRow::Track(
            bae_import_base::types::ReleaseEditTrackRow {
                edit: RawTrackEdit {
                    id: added.file.file_id.clone(),
                    title,
                    person_assignments: TrackPersonAssignments::AlbumPeople,
                    file: None,
                },
                context: bae_import_base::ReleaseEditTrackContext {
                    side: added.position.side(),
                    source: bae_import_base::MappingContainer {
                        file_id: added.file.file_id,
                        name: added.file.name,
                    },
                    start_ms: 0,
                    duration_ms: added.duration_ms,
                    listed_length_ms: None,
                    position_text: added.position.text(),
                    sheet: None,
                },
                audition: bae_import_base::TrackAudition::Unsaved,
                artists: None,
            },
        ))
    }
}
