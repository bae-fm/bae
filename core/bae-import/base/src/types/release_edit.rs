//! A release edit as it is written: the values an edit saves and the rule
//! every saved edit holds, and the form a library release's editor holds.

use super::*;
use bae_diagnostics::kind_only_error;

/// Every field the edit-metadata sheet may change: what it types, and what
/// the pressing is.
///
/// Records and provenance are out of scope: the release's records and the
/// release's metadata provenance are untouched. So is the stored catalog
/// release, so a later reset can still re-seed from what the source said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseUserEdit {
    pub metadata: ReleaseMetadataEdit,
    /// What the pressing the edit claims is.
    pub facts: bae_types::pressing::PressingFacts,
}

impl ReleaseUserEdit {
    /// The pressing the edit claims: either the whole of a picked release's,
    /// or [`bae_types::pressing::Pressing::blank()`] filled in with what the
    /// person knows (file metadata or direct entry).
    pub fn pressing(&self) -> bae_types::pressing::Pressing {
        bae_types::pressing::Pressing {
            typed: self.metadata.pressing.clone(),
            facts: self.facts.clone(),
        }
    }
}

/// An edit of a release's typed metadata: the album fields, what is typed of
/// its pressing, and each track's title and artists. Artist choices preserve
/// whether the person picked a library artist or left a credit; a credit is
/// resolved against the library when the edit commits. What the pressing is
/// changes one choice at a time ([`crate::PressingFactEdit`]), so this edit
/// says nothing of it.
///
/// For a release already in the library, `tracks` MUST have the same length as
/// the release's existing tracks; that editor cannot add or remove tracks
/// (that's a re-import, not an edit). An import's tracks are the included audio
/// units, and metadata application must describe that same ordered list.
///
/// `album_person_assignments` is the album's credit list in order; element *n*
/// is the `album_people` row at position *n*.
/// Empty is a validation error: every album has at least one artist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseMetadataEdit {
    pub album_title: String,
    pub album_person_assignments: Vec<Credited>,
    pub album_year: Option<i32>,
    pub pressing: bae_types::pressing::TypedPressing,
    pub tracks: Vec<TrackUserEdit>,
}

impl ReleaseMetadataEdit {
    /// Trim the album title and every track title, and drop blank artist names.
    /// The normalization the editor's [`RawReleaseEdit::shape`] performs on typed
    /// text, hoisted onto the wire type so MCP, which builds one
    /// field-for-field, gets the same treatment instead of
    /// writing whatever it was handed. Idempotent.
    pub fn normalized(mut self) -> Self {
        self.album_title = self.album_title.trim().to_string();
        self.album_person_assignments = Credited::normalized_list(self.album_person_assignments);
        for track in &mut self.tracks {
            track.title = track.title.trim().to_string();
            track.person_assignments.normalize();
        }
        self
    }

    /// The invariants a user-submitted edit holds: a non-blank album title, and
    /// at least one album artist. The single definition of the rule — the editor
    /// gates its Save button on it through [`RawReleaseEdit::shape`], and the
    /// library's write of a person's release edit enforces it on the write
    /// itself, so a surface that never opens the editor cannot write past it.
    ///
    /// Only a *user edit* is held to this. A release reseeded from sparse file
    /// tags carries deliberate blanks for the user to fill, and takes the write
    /// path that doesn't gate.
    pub fn validate(&self) -> Result<(), EditValidationError> {
        if self.album_title.trim().is_empty() {
            return Err(EditValidationError::EmptyAlbumTitle);
        }
        if self.album_person_assignments.is_empty() {
            return Err(EditValidationError::NoAlbumPerson);
        }
        for assignment in
            self.album_person_assignments.iter().chain(self.tracks.iter().flat_map(|track| {
                match &track.person_assignments {
                    TrackPersonAssignments::AlbumPeople => [].as_slice(),
                    TrackPersonAssignments::Explicit(assignments) => assignments.as_slice(),
                }
            }))
        {
            if assignment.artist.is_blank() {
                return Err(EditValidationError::EmptyPersonName);
            }
        }
        Ok(())
    }
}

/// Per-track user edits. Aligned positionally with the release's existing
/// tracks — element N edits track N (ordered as
/// `Records::get_tracks_for_release` returns them).
///
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackUserEdit {
    pub title: String,
    pub person_assignments: TrackPersonAssignments,
    /// The audio chosen for an import track. Import drafts require it.
    /// The library metadata editor uses `None` because it retains the stored
    /// audio without changing it.
    pub file: Option<AudioFile>,
}

/// The library album a draft files under when it is written: an import's, or
/// a library release editor's.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DraftAlbum {
    /// A new album, because the person picked no album and the draft's
    /// records name none the library holds.
    New,
    /// A new album the person picked, over what the records name.
    PickedNew,
    /// The album the draft's records name (see
    /// [`bae_records::Records::album_records_name`]); for a library release
    /// with no catalog applied, the album it is in.
    Named { album_id: String, line: AlbumLine },
    /// The album the person picked, over what the records name.
    Picked { album_id: String, line: AlbumLine },
}

/// How the album pick names a library album: its title, then its credit
/// line when the album credits anyone.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum AlbumLine {
    Untitled {
        artist_line: Option<bae_types::credits::CreditLine>,
    },
    /// The album credits no one, so its title names it alone.
    TitleAlone {
        title: String,
    },
    TitleAndPeople {
        title: String,
        artist_line: bae_types::credits::CreditLine,
    },
}

impl AlbumLine {
    /// The line of an album titled `title` whose credits print as
    /// `artist_line`.
    pub fn of(title: String, artist_line: bae_types::credits::CreditLine) -> Self {
        let artist_line = (!artist_line.is_empty()).then_some(artist_line);
        match (title.is_empty(), artist_line) {
            (true, artist_line) => Self::Untitled { artist_line },
            (false, None) => Self::TitleAlone { title },
            (false, Some(artist_line)) => Self::TitleAndPeople { title, artist_line },
        }
    }
}

/// What the person chose for the album a draft files under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlbumPick {
    /// Nothing: the album the draft's records name, else (for a library
    /// release) the album it is in, else a new album.
    Records,
    /// A new album, even where the records name one the library holds.
    New,
    /// This library album, over what the records name.
    Album { album_id: String },
}

/// A library release's values as an editor opens on them: the raw form,
/// what the editor shows beside the form, and the album the release is in.
/// The cover is not among them: the cover picker writes it at once, outside
/// any form, so it never makes an editor's values stale. A save refuses a
/// release whose values are no longer these.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReleaseEditSeed {
    pub edit: RawReleaseEdit,
    pub display: crate::ReleaseEditDisplayContext,
    /// The sheet places a person can restore before saving.
    pub sheet_places: std::collections::BTreeMap<String, bae_types::mediums::MediumSide>,
    /// The album the release is in.
    pub album_id: String,
    pub album_line: AlbumLine,
}

/// The values a person applied over a release's own, and the page on Discogs
/// that has the ones taken from Discogs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedValues {
    pub draft: crate::LibraryDraft,
    /// `None` when Discogs gave none: a catalog release that took nothing
    /// from it, the files' tags or the cleared values.
    pub discogs_page: Option<url::Url>,
}

/// What applying a catalog release in a release editor read: every value,
/// which the apply lays onto the release's tracks in order, and the records
/// the pick names, the applied one first, which link the release to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppliedCatalog {
    pub values: AppliedValues,
    pub records: Vec<bae_catalogs::records::ReleaseRecord>,
}

/// Why a change of the artists of a track row of a release editor's form was
/// refused. A title for a row that the form lacks is refused as
/// [`super::TypedRowGone`].
#[derive(Debug, thiserror::Error)]
pub enum FormTrackRefusal {
    /// The change names no row of the form.
    #[error("{0} is not a row of this form")]
    NotARow(String),
    /// The change is to the artists of the row of a track a save adds, which
    /// the editor does not offer, so this is bae's own fault.
    #[error("the track a save adds for {0} takes only a title")]
    ArtistsOfAddedRow(String),
}

kind_only_error!(FormTrackRefusal { NotARow, ArtistsOfAddedRow });

/// The form a library release's editor holds, and every read and save of
/// the editor takes: what the editor opened on, the form with each change
/// the person made, the values the person applied, the records a save
/// links the release to and the album they picked. Each change makes a new
/// form; nothing in core keeps one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseEditForm {
    pub release_id: String,
    /// The release as the library held it when the editor opened, or when
    /// its last save wrote it. A save refuses a release the library no
    /// longer holds so.
    pub opened: ReleaseEditSeed,
    pub edit: RawReleaseEdit,
    /// Every value the person applied over the release's own: a catalog
    /// release's, the files' tags, or the cleared values. A save writes each
    /// one, so nothing the release held before survives. `None` while the
    /// form holds the release's own values.
    pub applied: Option<AppliedValues>,
    /// The records a save links the release to in place of its own: an
    /// applied catalog's, the applied one first, or none once the person
    /// unlinked the release. `None` keeps the release's own.
    pub records: Option<Vec<bae_catalogs::records::ReleaseRecord>>,
    pub album_pick: AlbumPick,
    /// Each CUE sheet's picked side, disc or Ignored choice, by file id.
    /// Applying a catalog clears the side and disc picks.
    pub sheet_places: std::collections::BTreeMap<String, crate::folder_scanner::SheetPlace>,
    /// The audio file the person picked for each `FILE` line of a CUE
    /// sheet, by the sheet's file id and the line's text: a save binds the
    /// line to that file, reading it first. A catalog applied after a pick
    /// keeps it.
    pub sheet_files: Vec<bae_records::records::sheet_files::SheetFilePick>,
    /// The titles the person typed for the tracks a save adds, by the id of
    /// the audio file each plays whole. The draft's statements work out which
    /// tracks a save adds, and ignore a title for a file that gets none.
    pub added_titles: std::collections::BTreeMap<String, String>,
    /// How many label and barcode rows the person added to the form, which
    /// names the next one.
    added_rows: u32,
}

impl ReleaseEditForm {
    /// The form an editor opens with on `release_id` as `seed` holds it:
    /// nothing edited, applied or picked.
    pub fn opened_on(release_id: String, seed: ReleaseEditSeed) -> Self {
        Self {
            release_id,
            edit: seed.edit.clone(),
            opened: seed,
            applied: None,
            records: None,
            album_pick: AlbumPick::Records,
            sheet_places: std::collections::BTreeMap::new(),
            sheet_files: Vec::new(),
            added_titles: std::collections::BTreeMap::new(),
            added_rows: 0,
        }
    }

    /// Put one album-level field edit in the form ([`RawReleaseEdit::set_field`]),
    /// naming an added row by its count among the form's added rows.
    pub fn set_field(&mut self, edit: crate::DraftFieldEdit) -> Result<(), super::TypedRowGone> {
        let added = &mut self.added_rows;
        self.edit.set_field(edit, &mut || {
            *added += 1;
            format!("added-{added}")
        })
    }

    /// Whether a save would write anything the editor did not open on.
    pub fn changed(&self) -> bool {
        self.edit != self.opened.edit
            || self.applied.is_some()
            || self.records.is_some()
            || self.album_pick != AlbumPick::Records
            || !self.sheet_places.is_empty()
            || !self.sheet_files.is_empty()
    }

    /// The form with `applied`'s values in place of the form's and of the
    /// values applied before, linked to its records, and no side picked for
    /// any CUE sheet, since the catalog places the tracks; the album the
    /// person picked and each Ignored choice stay picked.
    pub fn applying(mut self, applied: AppliedCatalog) -> Self {
        self.sheet_places.retain(|_, place| *place == crate::folder_scanner::SheetPlace::Ignored);
        Self {
            edit: applied.values.draft.release_edit(),
            applied: Some(applied.values),
            records: Some(applied.records),
            ..self
        }
    }

    /// The form with `values` in place of the form's and of the values
    /// applied before: the files' tags, or the cleared values. The records,
    /// the sides picked for CUE sheets and the album pick stay as they are.
    pub fn applying_values(self, values: crate::LibraryDraft) -> Self {
        Self {
            edit: values.release_edit(),
            applied: Some(AppliedValues { draft: values, discogs_page: None }),
            ..self
        }
    }

    /// The form linked to no record: a save drops the release's records and keeps every value.
    pub fn unlinked(self) -> Self {
        Self { records: Some(Vec::new()), ..self }
    }

    /// Put a CUE sheet on a side or disc, or ignore it. Picking its opened
    /// side with no catalog applied clears the edit.
    pub fn with_sheet_place(
        mut self,
        sheet_file_id: String,
        place: crate::folder_scanner::SheetPlace,
    ) -> Result<Self, crate::ImportError> {
        let opened = self.opened.sheet_places.get(&sheet_file_id).ok_or_else(|| {
            crate::ImportError::Internal {
                detail: format!("the release form has no place for CUE sheet {sheet_file_id}"),
            }
        })?;
        if self.applied.is_none() && place.side() == Some(*opened) {
            self.sheet_places.remove(&sheet_file_id);
        } else {
            self.sheet_places.insert(sheet_file_id, place);
        }
        Ok(self)
    }

    /// The form with the `FILE` line `file_reference` of the CUE sheet
    /// `sheet_file_id` picked onto the release's audio file
    /// `audio_file_id`, or, for `None`, onto no audio, where a save deletes
    /// the tracks under the line. A pick of the file the editor opened the
    /// line on is no pick.
    pub fn with_sheet_file(
        mut self,
        sheet_file_id: String,
        file_reference: String,
        audio_file_id: Option<String>,
    ) -> Self {
        let opened = self.opened.display.tracks.iter().any(|track| {
            audio_file_id.as_ref() == Some(&track.source.file_id)
                && track.sheet.as_ref().is_some_and(|sheet| {
                    sheet.file_id == sheet_file_id && sheet.file_reference == file_reference
                })
        });
        self.sheet_files.retain(|pick| {
            pick.sheet_file_id != sheet_file_id || pick.file_reference != file_reference
        });
        if !opened {
            self.sheet_files.push(bae_records::records::sheet_files::SheetFilePick {
                sheet_file_id,
                file_reference,
                audio_file_id,
            });
        }
        self
    }

    /// The form with `edit` made to its album credits, which it keeps as a
    /// stored list is kept (see [`crate::RawReleaseEdit::set_album_people`]).
    pub fn with_album_people_edit(mut self, edit: crate::CreditsEdit) -> Self {
        let mut credits = std::mem::take(&mut self.edit.album_person_assignments);
        edit.apply(&mut credits);
        self.edit.set_album_people(credits);
        self
    }

    /// Whether `id` names an audio file of the release, whose id the row of
    /// the track a save adds for it takes.
    fn names_audio_file(&self, id: &str) -> bool {
        self.opened.display.tracks.iter().any(|track| track.source.file_id == id)
            || self.opened.display.files.iter().any(|file| file.file_id == id)
    }

    /// The form with `change` made to the row `id` names. A row of the
    /// release's tracks takes the change. The row of a track a save adds
    /// takes only its title, so a change of its artists is refused, as is a
    /// change to a row the form does not have.
    pub fn with_track_change(
        mut self,
        id: String,
        change: crate::TrackChange,
    ) -> Result<Self, crate::ImportError> {
        if self.edit.tracks.iter().any(|track| track.id == id) {
            self.edit.change_track(&id, change);
            return Ok(self);
        }
        if !self.names_audio_file(&id) {
            return Err(change.gone_row(&id, FormTrackRefusal::NotARow));
        }
        match change {
            crate::TrackChange::Title(title) => {
                self.added_titles.insert(id, title);
                Ok(self)
            }
            crate::TrackChange::Artists(_) => Err(FormTrackRefusal::ArtistsOfAddedRow(id).into()),
        }
    }

    pub fn ignored_sheet_ids(&self) -> impl Iterator<Item = &str> {
        self.sheet_places.iter().filter_map(|(file, place)| {
            (*place == crate::folder_scanner::SheetPlace::Ignored).then_some(file.as_str())
        })
    }

    /// What the form chose about the release's CUE sheets and the tracks a
    /// save adds, as the statements that lay the release out bind it.
    pub fn sheet_edits(&self) -> bae_records::records::sheet_files::SheetEdits {
        bae_records::records::sheet_files::SheetEdits {
            picks: self.sheet_files.clone(),
            ignored: self.ignored_sheet_ids().map(str::to_string).collect(),
            titles: self.added_titles.clone(),
        }
    }
}

/// What names one cover of a picker: a catalog's image by its address, an
/// image file by its id, or an embedded picture by its hash.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CoverKey {
    Remote(String),
    File(String),
    Embedded(String),
}

/// One image bae can show among a library release's files, as the editor's
/// Images section lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseImage {
    /// The id the library reads the file by: its release file's id.
    pub file_id: String,
    /// The file's own name, past the folders above it.
    pub name: String,
    /// Where the library reads the image's bytes from.
    pub source: bae_records::GallerySource,
    /// What names the image in the Change cover picker, which opens at it.
    pub key: CoverKey,
}

/// The head of a library release's editor, as the editor shows it beside one
/// form: the release's cover as it is now, the summary of its audio files as
/// the form lays them out, the catalogs that describe the release the form
/// holds, and the page its Discogs data notice opens.
#[derive(Debug, Clone, PartialEq)]
pub struct ReleaseEditHead {
    pub cover: Option<bae_records::ImageRef>,
    /// The summary of the release's audio.
    pub source_audio: Option<bae_records::source_audio::SourceAudioSummary>,
    /// The catalogs that describe the release the form holds: the applied
    /// catalog's records, the applied one first, else the release's own;
    /// `None` when none does.
    pub records: Option<Vec<bae_catalogs::records::ReleaseRecord>>,
    /// The page the editor's Discogs data notice opens, when it shows one.
    pub discogs_page: Option<url::Url>,
}

/// The title a track that plays a whole file takes from the file's name: the
/// name without its extension.
pub fn title_of_file_name(name: &str) -> String {
    std::path::Path::new(name)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or(name)
        .to_string()
}

/// The title of the track a save of a release editor's form adds for
/// `added`: the title the person typed, else the file's name without its
/// extension.
pub fn added_track_title(added: &bae_records::records::sheet_files::AddedFile) -> String {
    added.typed_title.clone().unwrap_or_else(|| title_of_file_name(&added.name))
}
