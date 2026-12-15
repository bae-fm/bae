//! A library release as its editor reads it, and the seed an editor opens
//! on: the release's form, tracks and album as the library holds them.

use super::*;
use bae_import_base::RawReleaseEdit;
use bae_import_base::RawTrackEdit;
use bae_import_base::TrackPersonAssignments;
use bae_records::records::release_edit_rows::EditorReleaseFacts;

/// A release as the editor reads it: its detail, its album's title, year and
/// artists, and its tracks' audio in release order.
pub struct ReleaseEditContext {
    pub detail: bae_records::DbReleaseDetail,
    pub track_groups: Vec<bae_records::DbTrackGroup>,
    pub album_title: String,
    pub album_year: Option<i32>,
    pub album_people: Vec<bae_records::credits::LibraryCredit>,
    pub tracks: Vec<bae_records::DbReleaseEditTrack>,
}

impl From<EditorReleaseFacts> for ReleaseEditContext {
    fn from(facts: EditorReleaseFacts) -> Self {
        let EditorReleaseFacts { detail, track_groups, album, album_people, tracks } = facts;
        Self {
            detail,
            track_groups,
            album_title: album.title,
            album_year: album.year,
            album_people,
            tracks,
        }
    }
}

/// The editor's seed for a release as `context` holds it, under the album
/// the release is in: the raw editor form that holds the album title and
/// artists, the release's pressing fields and each track's title and
/// artists. A track with no artist rows of its own seeds as taking the album's
/// artists; the album artists seed the album artist field.
pub(crate) fn release_edit_seed(
    context: ReleaseEditContext,
) -> Result<ReleaseEditSeed, ReleaseEditLoadError> {
    let ReleaseEditContext { detail, track_groups, album_title, album_year, album_people, tracks } =
        context;
    #[expect(
        clippy::read_group,
        reason = "kept finding: collects the sheet place of each track's sheet file into a map by file"
    )]
    let mut sheet_places = std::collections::BTreeMap::new();
    let tracks = tracks.into_iter().inspect(|track| {
        if let Some(sheet) = &track.sheet {
            sheet_places.insert(sheet.file_id.clone(), sheet.place.side);
        }
    });
    let display = bae_import_base::ReleaseEditDisplayContext::from_raw(&detail.files, tracks)?;
    let release = detail.release;
    let artist_line = bae_records::credits::library_line(&album_people);
    let edit = RawReleaseEdit {
        album_title: album_title.clone(),
        album_person_assignments: album_people
            .into_iter()
            .map(bae_import_base::Credited::of_library)
            .collect(),
        album_year: album_year.map(|year| year.to_string()).unwrap_or_default(),
        pressing: bae_import_base::RawPressingEdit::from_pressing(&release.pressing),
        tracks: track_groups
            .iter()
            .flat_map(|group| &group.tracks)
            .map(|entry| {
                let artists: Vec<bae_import_base::Credited> = entry
                    .artists
                    .iter()
                    .cloned()
                    .map(bae_import_base::Credited::of_library)
                    .collect();
                RawTrackEdit {
                    id: entry.id.clone(),
                    title: entry.title.clone(),
                    person_assignments: if artists.is_empty() {
                        TrackPersonAssignments::AlbumPeople
                    } else {
                        TrackPersonAssignments::Explicit(artists)
                    },
                    // An edit never binds a library track's audio again.
                    file: None,
                }
            })
            .collect(),
    };
    Ok(ReleaseEditSeed {
        edit,
        display,
        sheet_places,
        album_id: release.album_id,
        album_line: bae_import_base::AlbumLine::of(album_title, artist_line),
    })
}
