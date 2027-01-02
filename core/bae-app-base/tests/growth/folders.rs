//! The folders to import of the library: one that the reads name, among
//! others at each point that a folder to import reaches.

use crate::library::{folder_file, Holds, FOLDER};
use crate::lookups::{self, LookedUp};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::{LookupRef, MetadataRef, ReleaseRecord};
use bae_catalogs::search::MetadataResult;
use bae_diagnostics::{UiError, UiErrorCategory};
use bae_import::folder_scan_status::HeldRootScan;
use bae_import::folder_scanner::{
    CandidateFile, FileRole, FolderSidecar, ScanItem, ScannedFile, SidecarFiles, SkippedFile,
};
use bae_import::{
    AudioFile, CandidateMetadataDraft, FolderCandidate, FolderReleaseDecision, IdentifyRunId,
    RawTrackEdit, ReleaseLink,
};
use bae_import_tables::import_state::tests::metadata_draft;
use bae_import_tables::test_fixtures::{audio_layout_files, extracted_signals, triangulating};
use bae_import_tables::test_library as import;
use bae_import_tables::PickCoverFetched;
use bae_store::Store;
use bae_util::test_files::TestFolder;

/// The catalog's id of the album that the named folder is linked to, and of
/// the release that its identification found.
pub(crate) const LINKED: &str = "mb-linked";

/// The folder of four folders that the scan keeps apart, with an image of its
/// own that two groupings both want.
pub(crate) const BOX: &str = "Box";

/// The folder whose CUE sheet names one audio file, with others beside it.
pub(crate) const SHEETED: &str = "Sheeted Album";

/// The CUE sheet of [`SHEETED`], and the audio file that it names.
pub(crate) const SHEET: &str = "sheet.cue";
pub(crate) const SHEET_AUDIO: &str = "sheet.flac";

/// The folder that bae answered before reading its pictures, so that it waits
/// for its check. The person's search for it has no answer yet.
pub(crate) const CHECK_OWED: &str = "Answered Album";

/// The image of a folder that has one, and of an artist's folder.
pub(crate) const IMAGE: &str = "cover.jpg";

/// Image `number` of the named folder.
pub(crate) fn folder_image(number: usize) -> String {
    format!("{number:04}.jpg")
}

/// The size and the modification time of each file of the named folder.
pub(crate) const FILE_SIZE: u64 = 1_000;
pub(crate) const FILE_MODIFIED_AT_NS: i64 = 1;

/// The watched folder as the reads name what is in it.
pub(crate) struct Folders {
    pub(crate) library: import::Library,
    /// The hash of the files of the named folder.
    pub(crate) content_hash: String,
    /// The number of the search that the person typed for the named folder.
    pub(crate) search: i64,
    /// The hash of the picture in the tags of its first file.
    pub(crate) picture: String,
    /// The id of the reading of a catalog's release into a form.
    pub(crate) apply: String,
    /// The id of the check that [`CHECK_OWED`] owes against its pictures.
    pub(crate) owed_check: String,
}

/// The watched folder's scans: as many folders as the library has albums, ten
/// to an artist's folder, and the named one.
pub(crate) async fn folders(store: &Store, holds: Holds) -> Folders {
    let library = import::Library::on(store.clone()).await;
    let running = [(library.root.clone(), HeldRootScan::Running)];
    library.tables().hold_root_scans(running.into()).await.unwrap();
    library
        .write(library.scan_batch((0..holds.albums).map(|number| (other_folder(number), None))))
        .await;
    let artists = holds.albums / 10;
    let directories: Vec<_> =
        (0..artists).map(|artist| (library.path(&artist_folder(artist)), 1)).collect();
    library.tables().record_folder_scan_directories(&library.root, &directories).await.unwrap();
    for artist in 0..artists {
        artist_folders(&library, artist).await;
    }
    boxed(&library).await;
    sheeted(&library, SHEETED, holds.tracks).await;
    library.write(library.scan_batch([(CHECK_OWED.to_string(), None)])).await;
    let owes = library.candidate(CHECK_OWED);
    lookups::owe_check(&library, &owes).await;
    lookups::search(&library, &owes).await;
    let owed = library.tables().load_picture_check(&owes.files.content_hash()).await.unwrap();
    let owed_check = owed.expect("a check is owed").check_id;
    for artist in 0..artists {
        library.write(library.identifying(&other_folder(artist * 10 + QUEUED), "queued")).await;
    }
    let (content_hash, LookedUp { search, picture }) = named(&library, holds.tracks).await;
    let apply = lookups::start_apply(&library).await;
    Folders { library, content_hash, search, picture, apply, owed_check }
}

/// File `name` of `folder`, of the role `role`.
pub(crate) fn file(folder: &FolderCandidate, name: String, role: FileRole) -> CandidateFile {
    let path = folder.path.join(&name);
    let file = ScannedFile::new(path, name, FILE_SIZE, FILE_MODIFIED_AT_NS);
    let audio = matches!(role, FileRole::Audio);
    CandidateFile { file: if audio { file.with_test_flac_audio() } else { file }, role }
}

/// The named folder, with an audio file, an image and another file for each of
/// `tracks`. Its draft plays each audio file but the last. Returns the hash of
/// its files and what [`look_up`](lookups::look_up) wrote.
async fn named(library: &import::Library, tracks: usize) -> (String, LookedUp) {
    let mut named = library.candidate(FOLDER);
    named.files.files = (0..tracks)
        .map(|number| file(&named, folder_file(number), FileRole::Audio))
        .chain((0..tracks).map(|number| file(&named, folder_image(number), FileRole::Artwork)))
        .chain((0..tracks).map(|number| file(&named, format!("{number:04}.nfo"), FileRole::Other)))
        .collect();
    let content_hash = named.files.content_hash();
    library.write(library.store(ScanItem::Valid(named.clone()), None)).await;
    let mut verdict = import::verdict(LINKED, None);
    let findings = import::findings_of(&mut verdict);
    let other =
        MetadataResult { release_id: "mb-other".to_string(), ..findings.matches[0].clone() };
    findings.matches.push(other);
    findings.pressings.push(1);
    import::store_verdict(&library.db, &named, verdict).await;
    let album = MetadataRef::new(Catalog::MusicBrainz, LINKED.to_string()).unwrap();
    let link = ReleaseLink::Album(bae_identify::AlbumLink::new([album]).unwrap());
    library.tables().replace_link(&content_hash, Some(&link), &[]).await.unwrap();
    let looked_up = lookups::look_up(library, &named).await;

    let mut draft = metadata_draft("Named Album", "Person Name");
    let track = draft.tracks.pop().unwrap();
    draft.tracks = (0..tracks - 1)
        .map(|number| RawTrackEdit {
            file: Some(AudioFile::Standalone { file_id: folder_file(number) }),
            ..track.clone()
        })
        .collect();
    let metadata = CandidateMetadataDraft {
        draft: bae_import::pane::draft_of_edit(draft),
        provenance: None,
        cover: None,
    };
    let tables = library.tables();
    let read = import::as_read(&tables, &content_hash).await;
    tables.apply_source(&read, &named.key(), &metadata, &coven::UuidIds).await.unwrap();
    (content_hash, looked_up)
}

/// [`BOX`]: four folders that the scan keeps apart and the person combined two
/// by two. Its own image makes each grouping wait for the other.
async fn boxed(library: &import::Library) {
    let folders = [0, 1, 2, 3].map(|number| format!("{BOX}/Disc {number}"));
    let [first, second, third, fourth] = &folders;
    library
        .write(
            library.scan_batch(folders.iter().map(|folder| (folder.clone(), None)))
                + library.reading(BOX, FolderReleaseDecision::KeepAsSeparateReleases)
                + library.combine(&[first, second], "box a")
                + library.combine(&[third, fourth], "box b"),
        )
        .await;
    keep_image(library, BOX).await;
}

/// The scan reading `folder`: a CUE sheet of `tracks` tracks and the audio file
/// that it names, with as many other audio files.
pub(crate) async fn sheeted(
    library: &import::Library,
    folder: &str,
    tracks: usize,
) -> FolderCandidate {
    // The scan blocks its thread while it waits for its turn to open a file.
    let files = bae_util::test_spawn::on_blocking_pool(move || {
        let files = TestFolder::new();
        audio_layout_files::write_sheet_audio(&files, SHEET_AUDIO, tracks);
        files.write(SHEET, audio_layout_files::cue_sheet_text(SHEET_AUDIO, tracks));
        for number in 0..tracks {
            audio_layout_files::write_sheet_audio(&files, folder_file(number), tracks);
        }
        audio_layout_files::scan(files.path())
    })
    .await;
    let candidate = FolderCandidate { files, ..library.candidate(folder) };
    library.write(library.store(ScanItem::Valid(candidate.clone()), None)).await;
    candidate
}

/// The scan reading the image that the folder at `folder` has beside the
/// folders in it.
pub(crate) async fn keep_image(library: &import::Library, folder: &str) {
    let path = library.path(folder);
    let image = CandidateFile {
        file: ScannedFile::new(path.join(IMAGE), IMAGE.to_string(), FILE_SIZE, FILE_MODIFIED_AT_NS),
        role: FileRole::Artwork,
    };
    let sidecar = FolderSidecar {
        watched_folder_path: library.root.clone(),
        folder: path,
        files: SidecarFiles::Valid(vec![image]),
    };
    let tables = library.tables();
    let generation = tables.current_folder_scan_generation(&library.root).await.unwrap().unwrap();
    tables.save_folder_sidecar(&library.root, generation, &sidecar).await.unwrap().unwrap();
}

/// The folder of artist `artist`, which has the artist's ten folders.
pub(crate) fn artist_folder(artist: usize) -> String {
    format!("Artist {artist:03}")
}

/// Folder `number` of the others.
pub(crate) fn other_folder(number: usize) -> String {
    format!("{}/Album {number:04}", artist_folder(number / 10))
}

/// Which of an artist's ten folders waits to be identified.
pub(crate) const QUEUED: usize = 0;
/// Which of an artist's ten folders is combined with the next one.
pub(crate) const COMBINED: usize = 1;
/// Which of them is being identified.
pub(crate) const IDENTIFYING: usize = 3;
/// Which of them bae searched for, identified with a pick whose cover it doesn't
/// have, and linked to a catalog's release. The first artist's cover is still to
/// fetch, and each other artist's failed.
pub(crate) const LOOKED_UP: usize = 4;
/// Which of them failed to import.
pub(crate) const FAILED_IMPORT: usize = 6;
/// Which of them failed validation.
pub(crate) const INVALID: usize = 8;

/// Which of them this device imported.
pub(crate) const IMPORTED: usize = 9;

/// The number of the run that identifies a folder of artist `artist`.
pub(crate) fn run(artist: usize) -> u64 {
    artist as u64 + 1
}

/// The release of a catalog that the imported folder of artist `artist` is.
pub(crate) fn imported_release(artist: usize) -> String {
    format!("mb-imported-release-{artist}")
}

/// The grouping that combines the folders of artist `artist`.
pub(crate) fn grouping(artist: usize) -> String {
    format!("{artist}")
}

/// A scan finding the folders of another artist, `artist`, and what each of them
/// reaches.
pub(crate) async fn add_artist(library: &import::Library, artist: usize) {
    let folders = (0..10).map(|number| (other_folder(artist * 10 + number), None));
    library.write(library.scan_batch(folders)).await;
    artist_folders(library, artist).await;
}

/// What an artist's ten folders reach: each point of an import that the list
/// shows, with one folder that waits. The artist's folder has an image, which
/// the grouping of two of them takes.
async fn artist_folders(library: &import::Library, artist: usize) {
    let folder = |number: usize| other_folder(artist * 10 + number);
    let run = IdentifyRunId::of_number(run(artist));
    keep_image(library, &artist_folder(artist)).await;
    let mut invalid = library.invalid_at(std::path::Path::new(&folder(INVALID)), None);
    let image = file(&library.candidate(&folder(INVALID)), IMAGE.to_string(), FileRole::Artwork);
    invalid.files.push(SkippedFile::of_release_file(&image));
    library
        .write(
            library.identifying_in(run, &folder(IDENTIFYING), "running")
                + library.importing(&folder(5), "reading_files")
                + library.import_failed(&folder(FAILED_IMPORT))
                + library.skip(&folder(7))
                + library.store(ScanItem::Invalid(invalid), None)
                + library.combine(&[&folder(COMBINED), &folder(COMBINED + 1)], &grouping(artist)),
        )
        .await;
    let published = library
        .tables()
        .publish_candidate_run(
            &library.key(&folder(IDENTIFYING)),
            run,
            &triangulating(),
            Some(&extracted_signals()),
        )
        .await
        .unwrap();
    assert!(published);
    let looked_up = library.candidate(&folder(LOOKED_UP));
    lookups::look_up(library, &looked_up).await;
    // After the search, whose last step takes the files' tags for the draft and
    // so ends the fetch of a pick's cover.
    let cover = lookups::cover_to_fetch(library, &looked_up).await;
    if artist > 0 {
        let error = UiError::diagnostic(UiErrorCategory::Internal, "it broke");
        lookups::end_fetch(library, &cover, PickCoverFetched::Failed { error }).await;
    }
    lookups::link(library, &looked_up, artist).await;
    let record = LookupRef::new(LookupCatalog::MusicBrainz, imported_release(artist));
    let records = vec![ReleaseRecord::of_lookup(&record, Some(format!("mb-imported-{artist}")))];
    let imported = folder(IMPORTED);
    let (mut album, release) =
        library.imported_rows(&imported, "2026-01-01T00:00:00Z", "Imported Album");
    album.year = Some(1950 + i32::try_from(artist * 31 % 70).unwrap());
    library
        .write(library.import_of_rows(library.candidate(&imported), (album, release), records))
        .await;
}
