//! The reads a release editor shows beside the form it holds, one live query
//! for each thing it shows: the head (cover, audio line and records), the
//! album artists, the tracks, the files, the images, the album a save files
//! the release under, and the files a save reads first. Each takes the form in
//! its request and returns what its view draws; a write reruns only the reads
//! of what it changes.

use super::draft::{draft_row_of, FormParams};
use super::*;
use crate::draft_rows::DraftAlbumRow;
use bae_import_base::ArtistField;
use bae_import_base::DraftAlbum;
use bae_import_base::MappingFileRow;
use bae_import_base::ReleaseEditHead;
use bae_import_base::ReleaseImage;
use bae_import_base::TrackTableSide;
use bae_records::records::{
    EditorFileRowsParams, EditorFileRowsRow, EditorImageRowsParams, EditorImageRowsRow,
};

// The head of the editor of `release` for a form: the release's cover, the
// summary of its audio as the form's `edits` lay it out, what decides its
// Discogs data notice and the records the form shows ([`EditedHead`](bae_records::records::release::EditedHead)); no
// row once the library holds no such release.
coven::read!(
    EditorHead(release: String, relinked: bool, form_records: String, edits: String),
    r#"
    SELECT head.*
    FROM @bae_records::records::release::EditedHead(
        release: :release, relinked: :relinked, records: :form_records, edits: :edits) AS head
"#
);

// The form's album artists with how each stands to the library
// ([`FormPersonFields`](super::person_fields::FormPersonFields) part 0, of a
// form whose tracks name no artist of their own, `track_people` the empty JSON
// array); no row when the form names no album artist.
coven::read!(
    EditorAlbumArtists(album_people: String, track_people: String),
    r#"
    SELECT artist.*
    FROM @crate::release_edit::person_fields::FormPersonFields(
        album_people: :album_people, track_people: :track_people) AS artist
    WHERE artist.part = 0
"#
);

// The form's tracks in place order as the form lays them out
// ([`FormDraftTrackRows`]); no row when the release has no track.
coven::read!(
    EditorTracks(
        release: String,
        applied: bool,
        mediums: String,
        places: String,
        moves: String,
        edits: String,
        album_people: String,
        track_people: String,
        form_tracks: String,
    ),
    r#"
    SELECT track.*
    FROM @bae_records::records::release::ReleaseHasTracks(release: :release) AS held
    JOIN @crate::release_edit::draft::FormDraftTrackRows(
        release: :release, applied: :applied, mediums: :mediums, places: :places,
        moves: :moves, edits: :edits, album_people: :album_people,
        track_people: :track_people, form_tracks: :form_tracks) AS track
      ON held.has_tracks
    ORDER BY track.placed_medium, track.placed_position
"#
);

// The album a save of the form files the release under
// ([`FiledAlbum`](super::draft::FiledAlbum)).
coven::read!(
    EditorFiledAlbum(
        release: String,
        pick_kind: String,
        pick_album: Option<String>,
        linked: bool,
        records: String,
    ),
    r#"
    SELECT filed.*
    FROM @crate::release_edit::draft::FiledAlbum(
        release: :release, pick_kind: :pick_kind, pick_album: :pick_album, linked: :linked,
        records: :records) AS filed
"#
);

// The names of the audio files a save of the form reads before it writes, one
// row each in name order; no row when it reads none.
coven::read!(
    EditorFilesToRead(release: String, edits: String),
    r#"
    SELECT named.*
    FROM @bae_records::records::sheet_files::SheetFilesToRead(
        release: :release, edits: :edits) AS named
    ORDER BY named.file_to_read COLLATE natural_order
"#
);

/// A live read of one part of a release editor, set to the form the editor
/// holds: it delivers nothing until a form is set, and the part for the form
/// last set after.
pub type EditorPartRead<Part> =
    coven::ReconfigurableLiveQuery<Option<ReleaseEditForm>, Option<Part>, DbError>;

/// A live read of the part of a form that `read` binds, and `part` makes of
/// its rows.
fn follow<Q, Part>(
    store: &bae_store::Store,
    read: fn(&ReleaseEditForm) -> Result<Q, DbError>,
    part: fn(&ReleaseEditForm, Q::Rows) -> Result<Part, DbError>,
) -> EditorPartRead<Part>
where
    Q: coven::LiveReads,
    Part: Clone + PartialEq + Send + 'static,
{
    store
        .subscribe_reconfigurable(None, move |form: &Option<ReleaseEditForm>| {
            coven::Maybe::try_new(form.clone(), read)
        })
        .process(move |_, reads| {
            let Some((form, rows)) = reads else {
                return Ok(None);
            };
            part(&form, rows).map(Some)
        })
}

fn head_read(form: &ReleaseEditForm) -> Result<EditorHeadParams, DbError> {
    let form = FormParams::of(form)?;
    Ok(EditorHeadParams {
        release: form.release,
        relinked: form.relinked,
        form_records: if form.relinked { form.records } else { "[]".to_string() },
        edits: form.edits,
    })
}

fn head_of(
    form: &ReleaseEditForm,
    rows: Vec<EditorHeadRow>,
) -> Result<Option<ReleaseEditHead>, DbError> {
    let Some(row) = bae_store::at_most_one::<EditorHeadParams, _>(rows)? else {
        return Ok(None);
    };
    let edited = bae_records::records::edited_release_of(row.head)?;
    // The values the form applied replace the release's own, and their page
    // with them.
    let values_page = match &form.applied {
        Some(applied) => applied.discogs_page.clone(),
        None => edited.discogs_page,
    };
    Ok(Some(ReleaseEditHead {
        cover: bae_records::cover_ref(&form.release_id, edited.cover_version),
        source_audio: edited.source_audio,
        records: edited.records,
        discogs_page: values_page.or(edited.discogs_cover_page),
    }))
}

fn album_artists_read(form: &ReleaseEditForm) -> Result<EditorAlbumArtistsParams, DbError> {
    Ok(EditorAlbumArtistsParams {
        album_people: FormParams::of(form)?.album_people,
        track_people: "[]".to_string(),
    })
}

fn album_artists_of(
    _form: &ReleaseEditForm,
    rows: Vec<EditorAlbumArtistsRow>,
) -> Result<Option<ArtistField>, DbError> {
    bae_store::at_most_one::<EditorAlbumArtistsParams, _>(rows)?
        .map(|row| artist_field_of_json(&row.artist.field))
        .transpose()
}

fn tracks_read(form: &ReleaseEditForm) -> Result<EditorTracksParams, DbError> {
    let form = FormParams::of(form)?;
    let (applied, mediums, places) = form.basis.into_bindings();
    Ok(EditorTracksParams {
        release: form.release,
        applied,
        mediums,
        places,
        moves: form.moves,
        edits: form.edits,
        album_people: form.album_people,
        track_people: form.track_people,
        form_tracks: form.form_tracks,
    })
}

fn tracks_of(
    form: &ReleaseEditForm,
    rows: Vec<EditorTracksRow>,
) -> Result<Option<Vec<TrackTableSide>>, DbError> {
    let Some(names_artist) = rows.first().map(|row| row.track.names_artist) else {
        return Ok(None);
    };
    let release_id = &form.release_id;
    let unreadable = |error: bae_import_base::ReleaseEditLoadError| {
        DbError::unreadable(format!("the tracks of release {release_id}"), error)
    };
    let entries = rows
        .into_iter()
        .map(|row| draft_row_of(row.track)?.table_row(&unreadable))
        .collect::<Result<Vec<_>, _>>()?;
    bae_import_base::types::lay_out_tracks(entries, names_artist).map(Some)
}

fn files_read(form: &ReleaseEditForm) -> Result<EditorFileRowsParams, DbError> {
    let form = FormParams::of(form)?;
    let (applied, mediums, _) = form.basis.into_bindings();
    Ok(EditorFileRowsParams { release: form.release, applied, mediums, edits: form.edits })
}

fn files_of(
    form: &ReleaseEditForm,
    rows: Vec<EditorFileRowsRow>,
) -> Result<Option<Vec<MappingFileRow>>, DbError> {
    let release_id = &form.release_id;
    let files = rows
        .iter()
        .map(|row| match row.carried_file()? {
            bae_records::DbCarriedFile::File(file) => {
                Ok(MappingFileRow::File(bae_import_base::types::carried_file(&file)))
            }
            bae_records::DbCarriedFile::Sheet(sheet) => {
                let sheet_id = sheet.file_id.clone();
                bae_import_base::types::sheet_without_tracks_group(sheet)
                    .map(MappingFileRow::Sheet)
                    .map_err(|reason| {
                        DbError::unreadable(
                            format!("CUE sheet {sheet_id} in release {release_id}'s files"),
                            reason,
                        )
                    })
            }
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok((!files.is_empty()).then_some(files))
}

fn images_read(form: &ReleaseEditForm) -> Result<EditorImageRowsParams, DbError> {
    Ok(EditorImageRowsParams { release: form.release_id.clone() })
}

fn images_of(
    _form: &ReleaseEditForm,
    rows: Vec<EditorImageRowsRow>,
) -> Result<Option<Vec<ReleaseImage>>, DbError> {
    let images = rows
        .iter()
        .map(|row| {
            let image = row.image_file()?;
            Ok(ReleaseImage {
                file_id: image.id.clone(),
                name: bae_import_base::mapping::file_name(&image.original_filename).to_string(),
                source: bae_records::GallerySource::ReleaseFile { file_id: image.id.clone() },
                key: bae_import_base::CoverKey::File(image.id),
            })
        })
        .collect::<Result<Vec<_>, DbError>>()?;
    Ok((!images.is_empty()).then_some(images))
}

fn filed_read(form: &ReleaseEditForm) -> Result<EditorFiledAlbumParams, DbError> {
    let form = FormParams::of(form)?;
    Ok(EditorFiledAlbumParams {
        release: form.release,
        pick_kind: form.pick_kind.to_string(),
        pick_album: form.pick_album,
        linked: form.linked,
        records: form.records,
    })
}

fn filed_of(
    form: &ReleaseEditForm,
    rows: Vec<EditorFiledAlbumRow>,
) -> Result<Option<DraftAlbum>, DbError> {
    let release_id = &form.release_id;
    bae_store::at_most_one::<EditorFiledAlbumParams, _>(rows)?
        .map(|row| {
            DraftAlbumRow::of_choice(row.filed.kind, row.filed.album)?
                .album(&format!("the editor of release {release_id}"))
        })
        .transpose()
}

fn files_to_read_read(form: &ReleaseEditForm) -> Result<EditorFilesToReadParams, DbError> {
    let form = FormParams::of(form)?;
    Ok(EditorFilesToReadParams { release: form.release, edits: form.edits })
}

/// `None` while a save of `form` measures no audio, and else the files it
/// newly reads to do so, which may be none, as for a sheet it ignores.
fn files_to_read_of(
    form: &ReleaseEditForm,
    rows: Vec<EditorFilesToReadRow>,
) -> Result<Option<Vec<String>>, DbError> {
    let names: Vec<String> = rows.into_iter().map(|row| row.named.name().to_string()).collect();
    Ok((!form.sheet_edits().is_empty()).then_some(names))
}

impl ImportTables {
    /// The head of the editor of the form the request names: its cover, the
    /// summary of its audio and its records; `None` once the form's release
    /// is gone.
    pub fn subscribe_release_edit_head(&self) -> EditorPartRead<Option<ReleaseEditHead>> {
        follow(&self.store, head_read, head_of)
    }

    /// The form's album artists, each with how it stands to the library;
    /// `None` when the form names none.
    pub fn subscribe_release_edit_album_artists(&self) -> EditorPartRead<Option<ArtistField>> {
        follow(&self.store, album_artists_read, album_artists_of)
    }

    /// The release's tracks on the track table's sides and runs, each the
    /// form row that edits it; `None` when the release has no track.
    pub fn subscribe_release_edit_tracks(&self) -> EditorPartRead<Option<Vec<TrackTableSide>>> {
        follow(&self.store, tracks_read, tracks_of)
    }

    /// The files the release carries that no track plays from, in the
    /// release's file order, each CUE sheet none of whose tracks stay among
    /// them; `None` when it carries none.
    pub fn subscribe_release_edit_files(&self) -> EditorPartRead<Option<Vec<MappingFileRow>>> {
        follow(&self.store, files_read, files_of)
    }

    /// The images bae can show among the release's files, in the release's
    /// file order; `None` when it has none.
    pub fn subscribe_release_edit_images(&self) -> EditorPartRead<Option<Vec<ReleaseImage>>> {
        follow(&self.store, images_read, images_of)
    }

    /// The album a save of the form files the release under.
    pub fn subscribe_release_edit_filed_album(&self) -> EditorPartRead<Option<DraftAlbum>> {
        follow(&self.store, filed_read, filed_of)
    }

    /// The names of the audio files a save reads before it writes, in name
    /// order; `None` while a save measures no audio (the form moves no `FILE`
    /// line onto another file and ignores no sheet); an empty list when the
    /// save measures audio and reads no new file, as when it ignores a sheet.
    pub fn subscribe_release_edit_files_to_read(&self) -> EditorPartRead<Option<Vec<String>>> {
        follow(&self.store, files_to_read_read, files_to_read_of)
    }
}
