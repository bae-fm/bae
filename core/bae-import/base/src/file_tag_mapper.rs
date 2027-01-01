//! Projects stored file-tag readings into editable import metadata.
//!
//! Reads embedded ID3v1/ID3v2/Vorbis-comment/MP4-ilst tags from a rip's audio
//! files and reads them into the same `ReleaseValues` a catalog release's
//! reading produces. The editable confirmation page lets the user correct
//! anything the tags got wrong.
//!
//! File tags name no catalog, so a release seeded from them carries no
//! records. The release provenance is `FileMetadata`. Lookup signals such as OCR,
//! DiscID, and barcode are not part of this path.
//!
//! Album facts are what the files (or the CUE sheets) that state one say
//! together (`TaggedAlbum::of`): the value they all give, else none, so a field
//! they state differently stays empty; titles differing only by a trailing disc
//! marker agree. Each file's
//! dates name the album's year and the pressing's by the one year
//! rule (`StatedYears::of`). Source codecs are physical audio facts, not
//! release media, so the pressing's media stay unstated.

use super::file_tag_reader::non_empty;
#[cfg(test)]
use super::file_tag_reader::LoftyFileTagReader;
#[cfg(test)]
use super::file_tag_snapshot::read_observed;
use super::file_tag_snapshot::{FileTagFact, TagReading};
use crate::folder_scanner::CategorizedFiles;
#[cfg(test)]
use crate::folder_scanner::ScannedFile;
use crate::ImportError;
use bae_catalogs::credits::ArtistCredit;
use bae_catalogs::release_values::{ReleaseValues, TrackCredits, TrackValues};
use bae_types::pressing::Pressing;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;

pub mod album;

use album::{same_names, TaggedAlbum, UnitAlbum};

/// One audio file's tags, by its path among the release's files.
#[derive(Clone, Copy)]
pub struct PathTags<'a> {
    pub relative_path: &'a str,
    pub tags: &'a TagReading,
}

impl<'a> From<&'a FileTagFact> for PathTags<'a> {
    fn from(fact: &'a FileTagFact) -> Self {
        Self { relative_path: &fact.observation.relative_path, tags: &fact.tags }
    }
}

/// Read the embedded tags of a rip's audio files.
///
/// `audio_files` is the rip's audio files, in `folder`, in the order its
/// tracks play; each track is numbered by its file's DISCNUMBER/TRACKNUMBER
/// tags, else by the numbers its name starts with, else by its position.
/// `folder_name` is the rip's containing folder — the album-title fallback when
/// no file carries an ALBUM tag.
///
/// Seeds whatever the files carry and leaves the rest for the user. Missing
/// album-level fields become editable blanks, never errors: the album title
/// falls back to `folder_name` where no file states one, the album artist is
/// none where no file names one, and a missing track TITLE falls back to the
/// file stem. The form's save-gate (`RawReleaseEdit::shape` →
/// `EmptyAlbumTitle` / `NoAlbumArtist`) makes the user fill any blank before
/// committing, so no fabricated default is ever written.
///
/// Errors only when `audio_files` is empty (an album has at least one track) or
/// a file can't be read. A file whose tags do not parse states nothing.
///
/// The reader's tests reach it through here, with real tagged files; an import
/// reads a candidate's stored tag reading ([`file_metadata_values`]).
#[cfg(test)]
pub fn read_file_tags(
    folder: &bae_util::test_files::TestFolder,
    audio_files: &[PathBuf],
    folder_name: Option<&str>,
) -> Result<ReleaseValues, ImportError> {
    if audio_files.is_empty() {
        return Err(ImportError::FileTags {
            detail: "file-tag seeding requires at least one audio file".to_string(),
        });
    }

    let scanned = audio_files
        .iter()
        .map(|path| -> Result<ScannedFile, ImportError> {
            let metadata = folder.metadata(path);
            let relative_path = path
                .file_name()
                .map(|name| coven::path_text(Path::new(name)))
                .ok_or_else(|| ImportError::FileTags {
                    detail: format!("audio file path {} has no filename", path.display()),
                })?;
            Ok(ScannedFile::new(
                path.clone(),
                relative_path,
                metadata.len(),
                crate::folder_scanner::file_modified_at_ns(path, &metadata)
                    .map_err(|error| ImportError::FileTags { detail: error.to_string() })?,
            ))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let readings = scanned
        .iter()
        .map(|file| -> Result<_, ImportError> {
            let (_, read) =
                read_observed(file, &LoftyFileTagReader, bae_util::test_files::place())?;
            Ok((&file.relative_path, TagReading::of(read.map(|read| read.tags))))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let tags = readings
        .iter()
        .map(|(relative_path, tags)| PathTags { relative_path, tags })
        .collect::<Vec<_>>();
    file_tag_facts_values(&tags, folder_name)
}

pub fn file_tag_facts_values(
    extracted: &[PathTags<'_>],
    folder_name: Option<&str>,
) -> Result<ReleaseValues, ImportError> {
    if extracted.is_empty() {
        return Err(ImportError::FileTags {
            detail: "file-tag seeding requires at least one audio file".to_string(),
        });
    }
    let album = TaggedAlbum::of(
        extracted.iter().map(|fact| UnitAlbum::of_file(fact.tags.stated())),
        folder_name,
    );
    Ok(file_tag_release_values(album, tag_tracks(extracted)))
}

/// One track as files or a CUE sheet state it, before the folder's discs are
/// laid out as mediums.
pub struct TagTrack {
    title: String,
    /// The disc it states, `None` where it states none.
    disc: Option<u32>,
    number: Option<std::num::NonZeroU32>,
    /// The artists it names (a file's ARTIST, a CUE track's PERFORMER), in
    /// order.
    artists: Vec<String>,
}

/// The tracks loose files' tags state, one per file.
pub fn tag_tracks(extracted: &[PathTags<'_>]) -> Vec<TagTrack> {
    extracted
        .iter()
        .map(|t| {
            let tags = t.tags.stated();
            // The scanner only admits files with a recognised audio extension, so
            // every path here has a stem. A `None` would mean that invariant broke
            // upstream — panic rather than fabricate a "Track N" placeholder.
            let title = tags.title.clone().unwrap_or_else(|| {
                Path::new(t.relative_path)
                    .file_stem()
                    .map(|s| s.to_string_lossy().into_owned())
                    .expect("scanned audio file relative path has a stem")
            });

            // The tags' numbers, else the ones the file's name starts with. A
            // file stating no disc claims no grouping; one stating no track is
            // numbered by its place on its disc.
            let numbers = tags.numbers.or_file_name(t.relative_path);
            TagTrack {
                title,
                disc: numbers.disc,
                number: numbers.track.and_then(std::num::NonZeroU32::new),
                artists: tags.track_artists.clone(),
            }
        })
        .collect()
}

/// The credits of artists files or sheets name. The source provides only
/// display names here, so the sort names and source artist ids stay absent,
/// and no joining words: the line prints the default separator.
pub fn named_credits(names: &[String]) -> Vec<bae_catalogs::credits::SourceCredit> {
    names
        .iter()
        .map(|name| bae_catalogs::credits::SourceCredit::plain(ArtistCredit::named(name)))
        .collect()
}

/// The values the file-tag and CUE-sheet readers share: one medium per disc
/// the tracks state ([`bae_types::mediums::by_disc`]). A track naming the album's
/// artists, or none, takes the album's credits; one naming others has its own.
/// A compilation is credited to the various-artists artist, and each of its
/// tracks keeps the artists it names.
pub fn file_tag_release_values(album: TaggedAlbum, tags: Vec<TagTrack>) -> ReleaseValues {
    let numbering: Vec<_> = tags.iter().map(|track| (track.disc, track.number)).collect();
    let (mediums, places) = bae_types::mediums::by_disc(&numbering);
    let album_artists = album.credited_artists();
    let tracks: Vec<TrackValues> = tags
        .into_iter()
        .zip(places)
        .map(|(track, place)| TrackValues {
            title: track.title,
            place,
            stated_length_ms: None,
            credits: if track.artists.is_empty()
                || (!album.compilation && same_names(&track.artists, &album_artists))
            {
                TrackCredits::AlbumArtists
            } else {
                TrackCredits::Own(named_credits(&track.artists))
            },
            roles: Vec::new(),
            works: Vec::new(),
        })
        .collect();
    ReleaseValues {
        album_title: album.title,
        album_credits: named_credits(&album_artists),
        album_year: album.years.album,
        pressing: Pressing {
            typed: bae_types::pressing::TypedPressing {
                year: album.years.pressing,
                ..Default::default()
            },
            ..Pressing::blank()
        },
        mediums,
        release_roles: Vec::new(),
        works: Default::default(),
        tracks,
    }
}

/// What the tags of a folder's playable files call the release, for the
/// Skipped tab: the title and artists they agree on, as a draft would take
/// them. `None` where they state no title, or state it differently. The
/// files' tags are given in name order.
pub(crate) fn skipped_tags<'a>(
    files: impl Iterator<Item = &'a crate::file_tag_snapshot::FileTags>,
) -> Option<crate::folder_scanner::SkippedTags> {
    let album = TaggedAlbum::of(files.map(UnitAlbum::of_file), None);
    let artists = album.credited_artists();
    (!album.title.is_empty()).then(|| crate::folder_scanner::SkippedTags {
        album_title: album.title,
        artist: (!artists.is_empty()).then(|| {
            bae_types::credits::CreditLine::from_stored(
                artists.iter().map(|name| (name.as_str(), None)),
            )
        }),
    })
}

/// The name a compilation's album credit is given where the tags only flag
/// one.
const VARIOUS_ARTISTS_NAME: &str = "Various Artists";

/// What the file tags and CUE sheets say its audio units are, one track per
/// unit in the folder's order: a loose file's tags for it, and a bound CUE
/// sheet's tracks for the slices it carves.
pub fn file_metadata_values<'a>(
    categorized: &CategorizedFiles,
    tags: impl IntoIterator<Item = impl Into<PathTags<'a>>>,
    folder_name: Option<&str>,
) -> Result<ReleaseValues, ImportError> {
    let tags = tags.into_iter().map(Into::into).collect::<Vec<PathTags<'a>>>();
    let audio_file_ids =
        categorized.audio().map(|file| file.relative_path.as_str()).collect::<Vec<_>>();
    let tagged_file_ids = tags.iter().map(|fact| fact.relative_path).collect::<Vec<_>>();
    if audio_file_ids != tagged_file_ids {
        return Err(ImportError::FileTags {
            detail: "file-tag snapshot does not describe the candidate's current audio files"
                .to_string(),
        });
    }

    use super::audio_layout::{audio_layout, UnitContribution};
    let layout = audio_layout(categorized);
    let loose_facts = layout
        .iter()
        .filter(|(_, contribution)| matches!(contribution, UnitContribution::Whole))
        .map(|(file, _)| {
            *tags
                .iter()
                .find(|fact| fact.relative_path == file.relative_path)
                .expect("snapshot file IDs were checked against candidate audio")
        })
        .collect::<Vec<_>>();
    let sheets = layout
        .iter()
        .flat_map(|(_, contribution)| match contribution {
            UnitContribution::Runs(sheets) => {
                sheets.iter().map(|bound| bound.sheet).collect::<Vec<_>>()
            }
            _ => Vec::new(),
        })
        .collect::<Vec<_>>();
    if sheets.is_empty() {
        return file_tag_facts_values(&loose_facts, folder_name);
    }
    let album = TaggedAlbum::of(sheets.iter().map(|sheet| UnitAlbum::of_sheet(sheet)), folder_name);
    let mut loose_tracks = tag_tracks(&loose_facts).into_iter();
    let mut tracks = Vec::new();
    for (_, contribution) in layout {
        match contribution {
            UnitContribution::Whole => {
                tracks.push(loose_tracks.next().expect("one track per loose audio file"))
            }
            UnitContribution::Runs(sheets) => {
                for bound in sheets {
                    let disc = bound.place.side().expect("a carving sheet is on a side").medium;
                    tracks
                        .extend(bound.sheet.playable_tracks().map(|track| cue_track(track, disc)));
                }
            }
            UnitContribution::SpokenFor => {}
        }
    }
    Ok(file_tag_release_values(album, tracks))
}

pub fn cue_track(track: &crate::cue_sheet::CueTrack, disc: u32) -> TagTrack {
    TagTrack {
        title: non_empty(track.title.clone()).unwrap_or_default(),
        disc: Some(disc),
        number: std::num::NonZeroU32::new(track.number),
        artists: non_empty(track.performer.clone()).into_iter().collect(),
    }
}

#[cfg(test)]
#[path = "file_tag_mapper_tests.rs"]
pub mod tests;
