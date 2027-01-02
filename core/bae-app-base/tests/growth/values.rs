//! What each parameter of the reads binds: the ids of the rows the library
//! names, and the place in each list that a window of it starts at.

use crate::extras::{
    embedded_hash, embedded_picture, image_file, sheet, sheet_line, trackless_release,
    unplayed_file, uploading_release, LANGUAGE, OTHER_NAME, TILED, UNPLAYED,
};
use crate::folders::{
    artist_folder, folder_image, grouping, imported_release, other_folder, run, BOX, CHECK_OWED,
    COMBINED, FAILED_IMPORT, FILE_MODIFIED_AT_NS, FILE_SIZE, IDENTIFYING, IMAGE, IMPORTED, INVALID,
    LINKED, LOOKED_UP, SHEET, SHEETED, SHEET_AUDIO,
};
use crate::library::{
    arranged_track, band_member, catalogued_group, credited_release, credited_track, credited_work,
    folder_file, label, label_name, person, GrownLibrary, CATALOG_COVER, FOLDER, LACKED_ALBUM,
    LACKED_WORK, MUSICBRAINZ_PERSON, PARTS,
};
use crate::lookups::{linked_group, linked_release, FOUND};
use crate::Asked;
use bae_import::watched_path::paths_below;
use bae_import::CandidateKey;
use bae_records::test_fixtures::bulk_library;
use bae_records::test_fixtures::long_release::{MANY_CREDITS_ALBUM, MANY_CREDITS_RELEASE};
use bae_types::credit_role::{CreditRoleKind, CreditedAs};
use coven::growth::{DeclaredParameter, DeclaredRead};
use coven::types::Value;
use serde_json::json;

/// How many rows one window of a list reads: the macOS list's page.
const WINDOW: i64 = 50;

fn text(value: impl Into<String>) -> Value {
    Value::Text(value.into())
}

fn list(value: &serde_json::Value) -> Value {
    Value::Text(value.to_string())
}

fn yes(value: bool) -> Value {
    Value::Integer(i64::from(value))
}

impl GrownLibrary {
    /// What `parameter` of `read` binds for what the read is `asked`, or none
    /// for a parameter this test has no value for.
    pub(crate) fn value(
        &self,
        read: &DeclaredRead,
        parameter: &DeclaredParameter,
        asked: Asked,
    ) -> Option<Value> {
        (asked == Asked::Filtered)
            .then(|| narrowing(read, parameter))
            .flatten()
            .or_else(|| self.value_beside(read, parameter, asked))
            .or_else(|| self.value_of(read, parameter))
            .or_else(|| shared(&parameter.name, &parameter.ty))
    }

    /// What a read binds that has no row for what the others name: a folder at
    /// the point of an import that the read is about, or an id that names
    /// nothing, where the read lists those.
    fn value_beside(
        &self,
        read: &DeclaredRead,
        parameter: &DeclaredParameter,
        asked: Asked,
    ) -> Option<Value> {
        let key = |number| self.folders.library.key(&other_folder(number)).as_bytes().to_vec();
        let hex_of = |path: &std::path::Path| hex::encode_upper(coven::path_bytes(path));
        let path = |folder: &str| self.folders.library.path(folder);
        let blob = |path: std::path::PathBuf| Value::Blob(coven::path_bytes(&path));
        let name = read.path.rsplit("::").next()?;
        Some(match (name, parameter.name.as_str()) {
            ("InvalidHead" | "InvalidOtherFiles" | "InvalidScan" | "InvalidImages", "key") => {
                Value::Blob(key(INVALID))
            }
            (
                "GroupingMembers" | "GroupingSeat" | "GroupingWithWatched" | "StoredGroupingBlock",
                "key",
            ) => Value::Blob(CandidateKey::grouping(&grouping(0)).as_bytes().to_vec()),
            ("GroupingsTouched", "touched") => list(&json!([hex::encode_upper(key(COMBINED))])),
            // What the catalogs list for the named person, and the queue of
            // their lists. A read of a section's part serves the *Albums*
            // section, the *Works* one where the works are asked for, and one
            // role's where the list is narrowed.
            (name, "kind") if asked == Asked::Works && reads_a_part(name) => text("works"),
            (name, "kind") if lists_albums(name) => text("albums"),
            (
                "ListedWorksLength" | "CatalogPartKeyAfterWorks" | "CatalogPartLastKeyAfterWorks",
                "kind",
            ) => text("works"),
            // A key past each item of a part, so the count passes them all.
            ("CatalogPartBefore", "order_key_0") => Value::Integer(2),
            // The works' rows alone, as the *Works* list counts them.
            (
                "ListedWorksLength" | "CatalogPartKeyAfterWorks" | "CatalogPartLastKeyAfterWorks",
                "max_section",
            ) => Value::Integer(0),
            // Just past the library's rows, where the part's keys are read.
            ("CatalogPartKeyAfterAlbums", "position") => {
                Value::Integer(i64::try_from(self.holds.credits).unwrap())
            }
            ("CatalogPartKeyAfterWorks", "position") => {
                Value::Integer(i64::try_from(self.holds.credits + PARTS).unwrap())
            }
            ("CatalogPartLastKeyAfterAlbums" | "CatalogPartLastKeyAfterWorks", "position") => {
                Value::Integer(i64::MAX)
            }
            ("NextListOnPages" | "NextListQueued", "now") => Value::Integer(i64::MAX),
            ("SoonestListRetry", "now") => Value::Integer(0),
            ("UnresolvedRoles" | "HasUnresolvedRoles" | "ListedTitles", "list_key") => {
                text("musicbrainz_roles")
            }
            ("UnresolvedRoles" | "HasUnresolvedRoles", "artist_key") => text(MUSICBRAINZ_PERSON),
            ("KeptCatalogCover", "url") => text(CATALOG_COVER),
            // The rows of the pages that bae keeps of an album and of a work that the
            // library lacks.
            (
                "LackedAlbumTracksOf"
                | "LackedAlbumCreditsOf"
                | "LackedAlbumWorksOf"
                | "LackedAlbumRecordsOf",
                "item",
            ) => text(LACKED_ALBUM),
            ("LackedWorkWritersOf" | "LackedWorkPartsOf", "work") => text(LACKED_WORK),
            ("CandidateStanding", "candidate_key") => Value::Blob(key(IDENTIFYING)),
            ("InFlightOfKeys", "keys") => list(&json!([hex::encode_upper(key(IDENTIFYING))])),
            ("StandingKeysOfFiles" | "CopiesInFlight", "content_hash") => {
                text(self.folders.library.files(&other_folder(IDENTIFYING)).content_hash)
            }
            ("CopiesInFlight" | "Answered", "file_edit_revision") => Value::Integer(0),
            // The next of every folder that waits.
            ("NextWaiting", "keys") => Value::Null,
            ("StoredFailure", "content_hash") => {
                text(self.folders.library.files(&other_folder(FAILED_IMPORT)).content_hash)
            }
            // The folder whose pick's cover is still to fetch.
            ("PickCoverOf", "content_hash") => {
                text(self.folders.library.files(&other_folder(LOOKED_UP)).content_hash)
            }
            // The folder that owes a check against its pictures.
            ("PicturesReadOf" | "PictureCheckOf", "content_hash") => {
                text(self.folders.library.files(CHECK_OWED).content_hash)
            }
            // The next of every check that waits, with none started.
            ("NextWaitingCheck", "started") => list(&json!([])),
            ("NextWaitingCheck", "keys") => Value::Null,
            ("NextWaitingCheck", "picked_first") => Value::Integer(1),
            // A run of that check, which goes on.
            ("StartedChecksOwed", "started") => {
                let files = self.folders.library.files(CHECK_OWED);
                list(&json!([{
                    "check_id": self.folders.owed_check,
                    "key": hex::encode(self.folders.library.key(CHECK_OWED).as_bytes()),
                    "content_hash": files.content_hash,
                }]))
            }
            ("StatesOf", "candidate") => text(self.folders.content_hash.clone()),
            ("WatchedAmong", "folders") => {
                list(&json!([hex::encode_upper(coven::path_bytes(&self.folders.library.root))]))
            }
            // The folder that the watched folder is in.
            ("WatchedBelow", bound @ ("first" | "past" | "folder")) => {
                let above = self.folders.library.root.parent().expect("a folder is above the root");
                let (first, past) = paths_below(above);
                Value::Blob(match bound {
                    "first" => first,
                    "past" => past,
                    _ => coven::path_bytes(above),
                })
            }
            ("AnchoredGrouping", "anchor") | ("BlockedInFolder", "folder") => blob(path(BOX)),
            // The folder of an artist, whose image one of its groupings took.
            ("ParentFilesReader" | "SidecarAt" | "OtherGenerationSidecarsUnder", "folder") => {
                blob(path(&artist_folder(0)))
            }
            ("OtherGenerationSidecarsUnder", "below_first") => {
                Value::Blob(paths_below(&path(&artist_folder(0))).0)
            }
            ("OtherGenerationSidecarsUnder", "below_past") => {
                Value::Blob(paths_below(&path(&artist_folder(0))).1)
            }
            ("SidecarsHolding", "paths") => {
                list(&json!([hex_of(&path(&artist_folder(0)).join(IMAGE))]))
            }
            // The other end of a range of the import list, and of the Storage
            // Manager's.
            ("ShownRangeBeside", "anchor") => Value::Blob(key(0)),
            ("StorageBeside" | "StorageBesideByStorage", "anchor") | ("StorageBetween", "from") => {
                text(bulk_library::release_id(0))
            }
            ("PlaceAdminChanges", "place") => text("library"),
            ("DownloadLineShown", "kind") => text("pin"),
            // The rows that one read alone names.
            ("InviteOfId", "invite") => text(self.shares.as_ref()?.invite.clone()),
            ("SetupOutcome", "operation") => Value::Integer(self.shares.as_ref()?.setup),
            ("OtherDeviceRegistration", "device") => {
                Value::Blob(self.store.device_id().0.to_be_bytes().to_vec())
            }
            ("ReleasesOffering", "action") => text("upload"),
            ("SavePresetShown", "id") => text(self.minted.preset.clone()),
            ("PersonPictureOf" | "OneKeptPersonPicture", "picture") => {
                text(self.minted.person_picture.clone())
            }
            ("TilePyramid", "name") => text(bae_util::fs::hash_bytes(TILED.as_bytes())),
            ("OriginalPathOf", "file_name") => text(UNPLAYED),
            ("EmbeddedPictureFiles", "picture") => text(embedded_picture()),
            ("EmbeddedPictureOfHash", "hash") => text(embedded_hash()),
            ("PreviewOfFile", "file") => text(image_file(0)),
            ("ReleaseMoves", "release") => text(uploading_release(0)),
            ("TracklessReleases", "releases") => list(&json!([trackless_release()])),
            // An edit that plays the CUE sheet's first line from another file.
            ("EditorFilesToRead", "edits") => list(&json!({
                "picks": [{
                    "sheet_file_id": sheet(),
                    "file_reference": sheet_line(0),
                    "audio_file_id": unplayed_file(),
                }],
                "ignored": [],
                "titles": {},
            })),
            ("GivenSidePlaces", "mediums") => list(&json!([{ "carrier": null, "sides": 1 }])),
            ("GivenSidePlaces", "places") => list(&json!([{ "medium": 1, "side": 1 }])),
            ("LabelsNamedBy", "release") => text(credited_release(0)),
            ("LabelsHoldingId", "discogs" | "musicbrainz") => text(label(0)),
            ("UnmergedLabelsKeyed", "key") => {
                text(bae_types::text_match::label_name_key(&label_name(0)))
            }
            ("DiscogsHolders", "record") => text("1"),
            ("MusicBrainzHolders", "record") => text(MUSICBRAINZ_PERSON),
            ("TextInLanguage", "language") => text(LANGUAGE),
            ("HoldersOfOtherName", "key") => {
                text(bae_types::text_match::person_name_key(OTHER_NAME))
            }
            // The scans before the one that found the folders.
            (
                "FolderOtherGenerationEntries"
                | "OtherGenerationEntries"
                | "OtherGenerationSidecars"
                | "OtherGenerationSidecarsUnder",
                "generation",
            ) => Value::Integer(0),
            ("ReleasesReadingFiles", "file_edit_revision") => Value::Integer(0),
            // A fold of the named folder's group.
            ("HiddenByFolds", "folded") => list(&json!([[
                hex_of(&self.folders.library.root),
                hex::encode_upper(artist_folder(0)),
            ]])),
            ("HiddenByFolds", "folds_only" | "folds_only_before") => yes(true),
            // One batch of a scan: the named folder, found again as it was, and
            // found with other files.
            ("ScanBatchReadings", "wanted") => {
                let (below_first, below_past) = paths_below(&path(FOLDER));
                let wanted = |at: usize, unchanged: bool| {
                    json!({
                        "at": at,
                        "root": hex_of(&self.folders.library.root),
                        "key": hex_of(&path(FOLDER)),
                        "folder": hex_of(&path(FOLDER)),
                        "above": json!([hex_of(&path(&artist_folder(0)))]).to_string(),
                        "below_first": hex::encode_upper(&below_first),
                        "below_past": hex::encode_upper(&below_past),
                        "tentative": unchanged,
                        "may_be_unchanged": unchanged,
                    })
                };
                list(&json!([wanted(0, true), wanted(1, false)]))
            }
            // The tags of one batch of a scan: the named folder's first track.
            ("StoredSongs", "wanted") => list(&json!([{
                "at": 0,
                "songs": [{
                    "path": hex_of(&path(FOLDER).join(folder_file(0))),
                    "size": FILE_SIZE,
                    "modified_at_ns": FILE_MODIFIED_AT_NS,
                }],
            }])),
            // The first image of the named folder, and the picture in its
            // first file.
            ("FolderPictureOwner", "source_path") => blob(path(FOLDER).join(folder_image(0))),
            ("FolderPictureOwner", "source_size") => {
                Value::Integer(i64::try_from(FILE_SIZE).unwrap())
            }
            ("FolderPictureOwner", "modified_at_ns") => Value::Integer(FILE_MODIFIED_AT_NS),
            ("StoredEmbeddedPicture" | "EmbeddedPictureOwner", "hash") => {
                text(self.folders.picture.clone())
            }
            // The folder with a CUE sheet.
            ("ShownSheetLineChoices", "key") => {
                Value::Blob(self.folders.library.key(SHEETED).as_bytes().to_vec())
            }
            ("ShownSheetLineChoices", "sheet") => text(SHEET),
            ("ShownSheetLineChoices", "line") => text(SHEET_AUDIO),
            // The search that the person typed, and the release it found.
            ("SearchRunMatches", "run") => Value::Integer(self.folders.search),
            ("SearchFirstListing", "release_id") => text(FOUND),
            // The run that identifies a folder.
            ("RunSignalsId", "run") => Value::Integer(run(0).cast_signed()),
            // A part of the named person's data that a download gave.
            ("DownloadGavePart", "field") => text("picture"),
            ("DownloadGavePart", "key") => text(""),
            // The release of a catalog that a folder is linked to.
            ("LinksClaimingReleases" | "ReleasesWithKeptAlbums", "releases") => {
                list(&json!([["musicbrainz", linked_release(0)]]))
            }
            ("LinksClaimingAlbums", "albums") => list(&json!([["musicbrainz", linked_group(0)]])),
            ("StoredUnfetched", "release_id") => text(linked_release(0)),
            ("GroupAlbumLinks", "release_group") => text(linked_group(0)),
            ("StepOfApply", "apply") => text(self.folders.apply.clone()),
            // The folder that this device imported, and its release.
            ("OriginOf", "content_hash") => {
                text(self.folders.library.files(&other_folder(IMPORTED)).content_hash)
            }
            ("AlbumRecordsNameOfJson", "records") => {
                list(&json!([["musicbrainz", "pressing", imported_release(0), null]]))
            }
            ("AlbumRecordsNameOfJson", "excluding") => list(&json!([])),
            // Credits of a name that no answer is stored for, and of the named
            // person.
            ("ChangedCreditAnswer", "credits") => list(&json!([{ "name_key": "no answer" }])),
            ("CreditCandidatesOfCredits", "credits") => list(&json!([{ "picked_id": person() }])),
            ("EditorAlbumArtists", "album_people") => {
                list(&json!([{ "position": 0, "person_id": person(), "name": "Person Name" }]))
            }
            ("LibraryStatusOfJson", "checks") => list(&json!([["none", "musicbrainz", null]])),
            ("MissingTracks", "tracks") | ("UnshownAlbums", "requested") => list(&json!(["none"])),
            _ => return None,
        })
    }

    /// What the parameters that name the library's rows bind.
    fn value_of(&self, read: &DeclaredRead, parameter: &DeclaredParameter) -> Option<Value> {
        let import = read.path.contains("import");
        let folder = self.folders.library.path(FOLDER);
        let hex_of = |path: &std::path::Path| hex::encode_upper(coven::path_bytes(path));
        let key = self.folders.library.key(FOLDER).as_bytes().to_vec();
        let content_hash = self.folders.content_hash.clone();
        let first_track = bulk_library::track_id(0);
        let last_track = bulk_library::track_id(self.holds.albums as u64 - 1);
        let halfway = i64::try_from(self.holds.albums / 2).unwrap();
        let asks = |name: &str| read.parameters.iter().any(|parameter| parameter.name == name);
        // What is below the folder a read names, or below the watched folder.
        let below = if asks("folder") { &folder } else { &self.folders.library.root };
        let parent = folder.parent().expect("the named folder is in another");
        Some(match parameter.name.as_str() {
            // What the person does with a release.
            "action" => text("pin"),
            // The person the downloads of people's data ask about.
            "queued" => text(person()),
            "pages" => list(&json!([person()])),

            // The named release and what is on it.
            "release" | "release_id" => text(MANY_CREDITS_RELEASE),
            "album" | "album_id" | "pick_album" => text(MANY_CREDITS_ALBUM),
            "track" if read.path.contains("playback") => text(first_track),
            "track" => text(self.release_tracks[0].clone()),
            "chosen" => text(MANY_CREDITS_RELEASE),
            "releases" if import => list(&json!([["musicbrainz", LINKED]])),
            "releases" | "release_ids" | "selected" => list(&json!([MANY_CREDITS_RELEASE])),
            "file" => text(self.release_file.clone()),
            "albums" if import => list(&json!([["musicbrainz", LINKED]])),
            "requested" | "albums" => list(&json!([MANY_CREDITS_ALBUM])),
            "cards" if read.path.ends_with("Between") => {
                let end = |number| {
                    json!({ "album_id": bulk_library::album_id(number),
                                           "section_id": bulk_library::artist_id(number) })
                };
                list(&json!([end(0), end(self.holds.albums as u64 - 1)]))
            }
            "cards" => list(&json!([{ "album_id": MANY_CREDITS_ALBUM, "section_id": null }])),

            // The named person and their works.
            "shown" if parameter.ty == "i64" => Value::Integer(WINDOW),
            "artist" | "person" | "person_id" | "band" | "shown" | "id" => text(person()),
            "first" if read.path.contains("people") => text(person()),
            "second" if read.path.contains("people") => text(band_member()),
            "people" if read.path.ends_with("UnheldCatalogPeople") => list(&json!([
                { "catalog": "MusicBrainz", "found": { "record_id": "none" } }
            ])),
            "people" => list(&json!([person()])),
            "work" => text(credited_work(0)),
            // The last album MusicBrainz lists for the named person, which the
            // library lacks.
            "item" | "item_key" => text(catalogued_group(self.holds.musicbrainz_listed().end - 1)),
            // The last work the catalogs list for them, which the library lacks.
            "work_key" => text(format!("catalogued work {}", self.holds.credits * 3 - 1)),

            // Two tracks that a selection runs between.
            "anchor" | "target" if asks("work") => text(credited_track(0)),
            "anchor" if asks("artist") => text(arranged_track(1)),
            "target" if asks("artist") => text(arranged_track(PARTS)),

            // The lists of tracks. The queue plays the library's albums, then
            // lists them again as added by hand, and numbers its entries on.
            "place" if read.path.contains("playback") => Value::Integer(halfway),
            "entry" if read.path.contains("UpNext") => Value::Integer(halfway * 2 + 1),
            // An entry halfway down the named playlist, with entries around it.
            "entry" if read.path.contains("entry_order") => {
                text(self.entries[self.entries.len() / 2].to_string())
            }
            "entry" => Value::Integer(1),
            "playlist" => text(self.playlist.clone()),
            "member" if read.path.contains("records") => text(person()),
            "member" => text(self.member.clone()),
            "anchor" if parameter.ty == "String" => text(first_track),
            "target" if parameter.ty == "String" => text(last_track),
            "picked" | "tracks" | "ids" => list(&json!([first_track, last_track])),

            // The named folder to import.
            "key" | "candidate_key" | "candidate" | "candidate_path" | "path" | "opened" => {
                Value::Blob(key)
            }
            "content_hash" => text(content_hash),
            "content_hashes" => list(&json!([content_hash])),
            "root" | "watched_folder_path" => {
                Value::Blob(coven::path_bytes(&self.folders.library.root))
            }
            "folder" => Value::Blob(coven::path_bytes(&folder)),
            "below_first" => Value::Blob(paths_below(below).0),
            "below_past" => Value::Blob(paths_below(below).1),
            // The named folder and the folder above it, inside the watched folder.
            "climb" => list(&json!([folder.as_path(), parent].map(|climbed| {
                let (below_first, below_past) = paths_below(climbed);
                json!({
                    "folder": hex_of(climbed),
                    "below_first": hex::encode_upper(below_first),
                    "below_past": hex::encode_upper(below_past),
                })
            }))),
            "keys" => list(&json!([hex::encode_upper(&key)])),
            "folders" | "touched" | "sidecars" => list(&json!([hex_of(&folder)])),
            "paths" => list(&json!([hex_of(&folder.join(folder_file(0)))])),
            "file_id" => text(folder_file(0)),
            "files" if read.path.ends_with("AnsweredOf") => {
                list(&json!([{ "content_hash": content_hash, "edit_revision": 0 }]))
            }
            "files" => list(&json!([content_hash])),
            "first" | "last" if parameter.ty.contains("CandidateKey") => Value::Blob(key),
            "above" => list(&json!([hex_of(&self.folders.library.root)])),
            "source_path" => Value::Blob(coven::path_bytes(&folder.join(folder_file(0)))),
            "to" => text(MANY_CREDITS_RELEASE),
            "from" if read.path.contains("identity_merges") => text(person()),

            // A place halfway down a list, and a key past its last row for a
            // read that counts the rows before one, so the read counts all of
            // them.
            "offset" | "position" | "index" => Value::Integer(halfway),
            name if name.starts_with("key_") && read.path.contains("Before") => {
                Value::Blob(vec![0xff])
            }
            // A key that sorts before each row, in a list sorted from its last
            // text to its first.
            "key_0" | "order_key_0" if from_last_text(read) => text("\u{10FFFF}"),
            "key_1" if from_last_text(read) && read.path.ends_with("ByName") => text("\u{10FFFF}"),
            // This list's window reads the rows at or below its key.
            name if name.starts_with("order_key_")
                && read.path.ends_with("PathDescendingWindow") =>
            {
                Value::Blob(vec![0xff])
            }
            _ => return None,
        })
    }
}

/// Whether the read named `name` reads the part of a section's list that the
/// catalogs add, whichever section it is: the *Albums* one, a role's or the
/// *Works* one.
fn reads_a_part(name: &str) -> bool {
    matches!(name, "CatalogPartTop" | "CatalogPartWindow" | "CatalogPartBefore")
}

/// Whether the read named `name` reads a section of albums of what the catalogs
/// list for a person.
fn lists_albums(name: &str) -> bool {
    reads_a_part(name)
        || matches!(
            name,
            "ListedAlbumsLength" | "CatalogPartKeyAfterAlbums" | "CatalogPartLastKeyAfterAlbums"
        )
}

/// Whether `read` reads a section of the works that the catalogs list, or of
/// the albums, by what it binds.
pub(crate) fn lists_albums_or_works(read: &DeclaredRead) -> bool {
    read.path.rsplit("::").next().is_some_and(reads_a_part)
}

/// What `parameter` of `read` binds to narrow a list to few of its rows or
/// none, or none for a parameter that narrows no list.
pub(crate) fn narrowing(read: &DeclaredRead, parameter: &DeclaredParameter) -> Option<Value> {
    let name = read.path.rsplit("::").next()?;
    let arranger = || text(CreditedAs::of(CreditRoleKind::Arranger).columns().role.to_string());
    Some(match parameter.name.as_str() {
        // The section of one of the person's roles, of what the catalogs list.
        "kind" if lists_albums(name) => text("role"),
        "role" if lists_albums(name) => arranger(),
        // The releases that are pinned whole, or uploaded: this library has
        // none.
        "pinned" | "stored" => Value::Integer(1),
        "filter" => text("needs_you"),
        "filter_text" => text("no such folder"),
        "role" if read.path.contains("person_albums") => arranger(),
        _ => return None,
    })
}

/// Whether `read`, which has the statement of one variant of its choice, sorts
/// its list by a text column first, from the last text to the first. The
/// variant or the read's own name says so.
fn from_last_text(read: &DeclaredRead) -> bool {
    let back =
        |name: &str| ["TitleBack", "ArtistBack", "AddedBack"].iter().any(|end| name.ends_with(end));
    back(&read.path)
        || read
            .statements
            .iter()
            .filter_map(|statement| statement.variant.as_deref())
            .any(|variant| back(variant) || variant == "Descending")
}

/// What a parameter that names no row of the library binds.
fn shared(name: &str, ty: &str) -> Option<Value> {
    let number = ty.contains("i64") || ty.contains("u64") || ty.contains("u32");
    Some(match name {
        // A window at the list's top, of one page.
        "limit" | "cap" | "count" | "rows" | "works" | "artist_limit" | "album_limit"
        | "song_limit" | "most" | "targets" => Value::Integer(WINDOW),
        "place" | "from" | "top" | "artist_offset" | "album_offset" | "song_offset" | "cursor"
            if number =>
        {
            Value::Integer(0)
        }
        "max_section" => Value::Integer(2),

        // The key a window starts at, which sorts before each row of the list.
        name if name.starts_with("key_") || name.starts_with("order_key_") => {
            if ty.contains("SortValue") {
                Value::Integer(i64::MIN)
            } else if number {
                Value::Integer(0)
            } else {
                text("")
            }
        }
        "from_at" => text("9999"),
        "from_id" | "at" => text(""),
        "low" => Value::Integer(0),
        "high" => Value::Integer(3_000),

        // The orders of the lists.
        "field_2" | "field_3" => text("name"),
        "first" | "second" => text("artist"),
        "third" | "fourth" => text("added"),
        "list_order" => text("newest_first"),

        // What each count is multiplied by in a list's order.
        "by_albums" | "by_releases" => Value::Integer(1),
        "by_works" | "then_by_works" | "then_by_releases" => Value::Integer(0),

        // An editor with no edits, of a release that no form filled in.
        "edits" | "unedited" => text("{}"),
        "mediums" | "moves" | "carving" | "form_records" | "form_tracks" | "records"
        | "album_people" | "track_people" | "checks" | "credits" | "wanted" => list(&json!([])),
        "applied" | "relinked" | "linked" | "names_descend" => yes(false),
        "pick_kind" => text("album"),

        // What names a row that this library has none of.
        "run" | "step" | "signals_id" | "operation" | "generation" | "file_edit_revision"
        | "source_size" | "modified_at_ns" => {
            if ty.starts_with("Option") {
                Value::Null
            } else {
                Value::Integer(1)
            }
        }
        "sheet" | "line" | "picture" | "invite" | "hash" | "release_group" | "apply" | "record"
        | "discogs" | "musicbrainz" | "identity" | "name" | "kind" | "queue" | "library"
        | "directory" | "audio" | "device" => text("none"),
        "urls" => list(&json!(["https://example.com/picture.jpg"])),

        // The rest of what a screen asks with.
        "source" | "catalog" => text("musicbrainz"),
        "language" => text("en"),
        "catalogs" | "as_band" | "grouping_releases" | "mirrors" => yes(true),
        "places" => list(&json!([0])),
        "commands" => list(&json!(["can_identify"])),
        "entries" => list(&json!({ "pending": "pending" })),
        "all" => text("pending"),

        // The releases whose files are on this device alone and not pinned, as
        // each one's are.
        "stored" | "pinned" if ty == "i64" => Value::Integer(0),

        // What narrows a list: nothing.
        "stored" | "filter" | "filter_text" | "pinned" | "excluding" | "role" | "role_words"
        | "acting" | "focus" | "besides" => Value::Null,
        "moved" if ty.starts_with("Option") => Value::Null,
        "moved" if number => Value::Integer(0),
        "folded" | "folded_before" | "closed" => list(&json!([])),
        "folds_only" | "folds_only_before" | "upward" | "keeps_selected" => yes(false),
        "tab" => text("pending"),
        "search" | "pattern" => text("*a*"),
        "text" | "typed" => text("a"),
        _ => return None,
    })
}
