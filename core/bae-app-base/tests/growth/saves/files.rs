//! The saves of what a folder to import has in it: its CUE sheets, its
//! pictures, the releases that the person combines, and the folder read again
//! after its files changed.

use crate::folders::{self, file, IMAGE, SHEET, SHEET_AUDIO};
use crate::library::folder_file;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::remote_image::{
    ArchiveCover, CoverLabel, CoverStanding, DownscaledCopy, RemoteImage, RemoteImageSet,
};
use bae_import::cover_art::PreparedCover;
use bae_import::folder_scan_status::{UnwatchedCause, WatchRefusal};
use bae_import::folder_scanner::{
    CandidateFileEdits, FileRole, ScanItem, SheetPlace, UserSheetBinding,
};
use bae_import::{FolderCandidate, IdentifyRunId, ImportPicture};
use bae_import_tables::import_state::tests::{metadata_draft, PaneControls};
use bae_import_tables::test_fixtures::triangulating;
use bae_import_tables::test_library as import;
use bae_import_tables::{
    FolderEntryToWrite, FolderReadAgain, FolderReadingCommit, ScanItemSeed, ScanItemToWrite,
};
use bae_pictures::{CopyFormat, PictureCopy, PictureStep};
use bae_util::content_type::ContentType;

/// Run the saves in a watched folder of their own, which the person then stops
/// watching.
pub(crate) async fn save(library: &import::Library) {
    let library = import::Library::watching(library.db.clone(), "/files").await;
    let sheeted = sheets(&library).await;
    combined(&library, &sheeted).await;
    pictures(&library).await;
    reread(&library).await;
    unwatched(&library).await;
    library.write(library.unwatch()).await;
}

/// The person deciding which audio file a CUE sheet describes and which disc it
/// is, and then deciding otherwise. Returns the folder with the sheet.
async fn sheets(library: &import::Library) -> FolderCandidate {
    let candidate = folders::sheeted(library, "Sheeted", 2).await;
    let other = UserSheetBinding::Describes { file_id: folder_file(0) };
    for (binding, disc) in [(other, 2), (UserSheetBinding::Cleared, 1)] {
        let mut edits = CandidateFileEdits::default();
        edits.sheet_bindings.set_reference(SHEET.into(), SHEET_AUDIO.into(), binding);
        let disc = bae_types::mediums::MediumSide::first_of(disc);
        edits.sheet_places.set(SHEET.into(), SheetPlace::On(disc));
        library.write(library.files_decided(&candidate, edits)).await;
    }
    candidate
}

/// The person combining the folder `sheeted` with another, which bae is
/// identifying, separating them and combining them again. A scan then finds another file in one, and later no
/// longer finds it.
async fn combined(library: &import::Library, sheeted: &FolderCandidate) {
    let mut disc = library.candidate("Disc");
    library.write(library.scan("Disc")).await;
    let grouping = bae_import::CandidateKey::grouping("sheeted and disc");
    let tables = library.tables();
    library.write(library.identifying("Disc", "queued")).await;
    let run = IdentifyRunId::of_number(2_000_000);
    let files = library.files("Disc");
    tables.take_next_identification(run, vec![disc.key()]).await.unwrap().expect("it waits");
    tables.start_candidate_run(&disc.key(), &files, run, &triangulating()).await.unwrap();
    let mut members = Vec::new();
    for key in [sheeted.key(), disc.key()] {
        let Some(ScanItem::Valid(member)) = tables.load_folder_scan_item(&key).await.unwrap()
        else {
            panic!("the scan stored {key}");
        };
        members.push(member);
    }
    tables
        .combine_releases(
            grouping.clone(),
            members.clone(),
            bae_import_tables::FoundReleases::Leave,
        )
        .await
        .unwrap();
    library.write(library.separate("sheeted and disc")).await;
    tables
        .combine_releases(grouping, members, bae_import_tables::FoundReleases::Leave)
        .await
        .unwrap();
    disc.files.files.push(file(&disc, "notes.txt".into(), FileRole::Other));
    library.write(library.store(ScanItem::Valid(disc), None) + library.finish_pass()).await;
    library.write(library.unscan("Disc")).await;
}

/// The cover of a catalog at `url`, with a copy of a smaller size.
pub(crate) fn cover(url: &str) -> ArchiveCover {
    let copy = DownscaledCopy { url: format!("{url}?500"), max_edge: 500 };
    ArchiveCover {
        image: RemoteImageSet { url: url.to_string(), downscaled: vec![copy] },
        label: CoverLabel::Lead { release_group: false },
        standing: CoverStanding::Stated,
    }
}

/// The covers that catalogs offer a folder, the person choosing among them, and
/// the copies that bae keeps of the folder's own pictures.
async fn pictures(library: &import::Library) {
    let tables = library.tables();
    for folder in ["Skipped", "Imported"] {
        let mut candidate = library.candidate(folder);
        candidate.files.files.push(file(&candidate, IMAGE.into(), FileRole::Artwork));
        let hash = candidate.files.content_hash();
        library.write(library.store(ScanItem::Valid(candidate.clone()), None)).await;

        let album = bae_catalogs::records::MetadataRef::new(Catalog::MusicBrainz, "mb-group");
        let link = bae_identify::AlbumLink::new([album.unwrap()]).unwrap();
        let link = bae_import::ReleaseLink::Album(link);
        tables.replace_link(&hash, Some(&link), &[]).await.unwrap();
        for url in ["https://covers.test/1", "https://covers.test/2"] {
            let link = tables.candidate_cover_link(&hash).await.unwrap().unwrap();
            tables
                .replace_candidate_covers(&hash, Some((link, vec![cover(url).into()])))
                .await
                .unwrap();
            let bytes = RemoteImage { bytes: vec![1, 2, 3], content_type: ContentType::Jpeg };
            let chosen = PreparedCover::Remote {
                image: cover(url).image,
                source: Catalog::MusicBrainz,
                fetched: bytes,
                pick_fetch: None,
            };
            let pane = PaneControls::of(&library.db, &candidate);
            pane.choose_cover(&hash, &chosen).await.unwrap();
        }
        let draft = metadata_draft(folder, "Artist Name");
        tables.replace_metadata(&hash, &candidate.key(), &draft, None, &[]).await.unwrap();

        let embedded =
            import::read_embedded_cover(&library.db, &candidate, folders::FILE_MODIFIED_AT_NS)
                .await;
        let image = candidate.files.artwork().next().unwrap().version.clone();
        for picture in [
            ImportPicture::Folder { file: image },
            ImportPicture::Embedded { candidate: candidate.key(), hash: embedded.hash },
        ] {
            let owned = tables.picture_owner(&picture, None).await.unwrap().unwrap();
            let copy = PictureCopy { format: CopyFormat::Jpeg, bytes: vec![1, 2, 3] };
            tables.store_picture_copy(&owned.owner, PictureStep::S192, &copy).await.unwrap();
        }
        if folder == "Skipped" {
            library.write(library.skip(folder)).await;
        } else {
            let rows = library.imported_rows(folder, "2026-01-01T00:00:00Z", "Imported Album");
            library.write(library.import_of_rows(candidate, rows, Vec::new())).await;
        }
    }
}

/// bae reading a folder again after its files changed: once with every file in
/// it, and once with only some of them left.
async fn reread(library: &import::Library) {
    let (tables, root) = (library.tables(), &library.root);
    let folders = ["Again/Disc 1", "Again/Disc 2"];
    for _ in 0..2 {
        folders::keep_image(library, "Again").await;
    }
    let directory = library.path(folders[0]);
    tables.record_folder_scan_directories(root, &[(directory.clone(), 1)]).await.unwrap();
    for found in [&folders[..], &folders[..1]] {
        let release = |folder: &&str| {
            FolderEntryToWrite::Release(ScanItemToWrite {
                item: ScanItem::Valid(library.candidate(folder)),
                seed: ScanItemSeed::Tags(None),
                folder_date: None,
            })
        };
        let commit = FolderReadingCommit {
            watched_folder_path: root.clone(),
            folder: "Again".into(),
            stamp: tables.begin_folder_reading(root).await.unwrap(),
            because: FolderReadAgain::Changed { directories: Some(vec![(directory.clone(), 2)]) },
            scanned_decisions: Vec::new(),
            items: found.iter().map(release).collect(),
            found: bae_import_tables::FoundReleases::Leave,
        };
        tables.commit_folder_reading(commit).await.unwrap();
    }
}

/// A pass over a folder that the system then refuses to watch.
async fn unwatched(library: &import::Library) {
    let (tables, root) = (library.tables(), &library.root);
    let generation = tables.current_folder_scan_generation(root).await.unwrap().unwrap();
    let refusal = WatchRefusal {
        directory: library.path("Again"),
        cause: UnwatchedCause::LimitReached,
        message: "it broke".into(),
    };
    assert!(tables.mark_folder_unwatched(root, generation, &refusal).await.unwrap());
}
