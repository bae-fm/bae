//! A candidate's cover picker: the catalogs' covers, its folder's images and
//! the pictures its audio embeds, the cover its draft chose, the one the
//! picker shows, and the writes that rerun its query.

use super::subscribe_cover_gallery;
use crate::types::{
    BridgeCoverFetch, BridgeCoverGallery, BridgeCoverGalleryRequest, BridgeCoverGroup,
    BridgeCoverItemLabel, BridgeCoverShown, BridgeGalleryCover,
};
use bae_bridge_shared::{
    BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType, BridgeCoverKey,
    BridgeCoverSelection, BridgeGalleryGroupKind, BridgeRemoteImageSet,
};
use bae_import::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, ScanItem, ScannedFile,
};
use bae_import::tables::ImportTables;
use bae_import::test_fixtures::tagged::{
    scanned_tagged_candidate_choosing_its_back_picture, store_fetched_covers, TaggedCandidate,
};
use bae_import::{FolderCandidate, RelativeFolder, ReleaseFileScope};
use bae_util::test_channels::HANG_GUARD;

/// The candidate folder `name` below `root`, holding `images`.
fn candidate(root: &std::path::Path, name: &str, images: &[&str]) -> FolderCandidate {
    let folder = root.join(name);
    let files = images
        .iter()
        .map(|image| CandidateFile {
            file: ScannedFile::new(folder.join(image), image.to_string(), 1_000, 1),
            role: FileRole::Artwork,
        })
        .collect();
    FolderCandidate {
        path: folder.clone(),
        file_root: folder,
        name: name.to_string(),
        files: CategorizedFiles { files, parts: Vec::new() },
        watched_folder_path: root.to_path_buf(),
        scope: ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: RelativeFolder::test(name),
        grouping: None,
    }
}

/// A library's store, and the folder that holds it.
async fn library() -> (bae_store::Store, bae_util::test_files::TestFolder) {
    let (store, temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    (store, temp)
}

/// The picker of the candidate at `key` as it reads now, asked to show
/// `focus`.
async fn read(
    store: &bae_store::Store,
    key: &bae_import::CandidateKey,
    focus: Option<BridgeCoverKey>,
) -> BridgeCoverGallery {
    let asked = Some(BridgeCoverGalleryRequest { candidate_key: key.clone().into(), focus });
    let mut live = subscribe_cover_gallery(store);
    live.requests().set(asked.clone()).unwrap();
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = live.next_inline().await.expect("the query stays open");
            if event.request == asked {
                break event.result.unwrap().expect("the live query answers the request").gallery;
            }
        }
    })
    .await
    .expect("the request delivers")
}

/// The covers of the groups `of_kind` picks, in order.
fn covers(
    gallery: &BridgeCoverGallery,
    of_kind: impl Fn(&BridgeGalleryGroupKind) -> bool,
) -> Vec<BridgeGalleryCover> {
    gallery
        .groups
        .iter()
        .filter(|group| of_kind(&group.kind))
        .flat_map(|group| group.pictures.clone())
        .collect()
}

fn file_key(name: &str) -> BridgeCoverKey {
    BridgeCoverKey::File { file_id: name.to_string() }
}

/// A scanned folder with two images and no link: the picker lists the images,
/// no catalog's group, no fetch, and shows the image the request focused,
/// else the first.
#[tokio::test]
async fn a_picker_lists_the_folder_s_images_and_shows_the_focused_one() {
    let (store, temp) = library().await;
    let tables = ImportTables::new(store.clone());
    let root = temp.path().join("watched");
    let scanned = candidate(&root, "Album", &["back.jpg", "cover.jpg"]);
    let key = scanned.key();
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(&root, generation, &ScanItem::Valid(scanned)).await.unwrap();

    let unfocused = read(&store, &key, None).await;
    let focused = read(&store, &key, Some(file_key("cover.jpg"))).await;

    assert_eq!(unfocused.fetch, BridgeCoverFetch::NotFetched);
    assert!(unfocused.shows_strip);
    assert_eq!(
        unfocused.groups.iter().map(|group| (&group.kind, group.count)).collect::<Vec<_>>(),
        [(&BridgeGalleryGroupKind::ReleaseFiles, 2)]
    );
    assert_eq!(unfocused.shown.map(|shown| shown.picture.key), Some(file_key("back.jpg")));
    assert_eq!(focused.shown.map(|shown| shown.picture.key), Some(file_key("cover.jpg")));
}

/// The picker lists the pictures the audio's tags embed, counting the files
/// that hold each, and shows the one the draft chose.
#[tokio::test]
async fn a_picker_lists_embedded_pictures_and_shows_the_chosen_one() {
    let (store, temp) = library().await;
    let root = temp.path().join("watched");
    let TaggedCandidate { key, front_hash, back_hash, .. } =
        scanned_tagged_candidate_choosing_its_back_picture(&store, &root).await;

    let gallery = read(&store, &key, None).await;

    let embedded = covers(&gallery, |kind| *kind == BridgeGalleryGroupKind::Embedded);
    let listed: Vec<_> = embedded
        .iter()
        .map(|cover| match &cover.label {
            BridgeCoverItemLabel::Embedded { picture_type, file_count, .. } => {
                (cover.key.clone(), *picture_type, *file_count)
            }
            other => panic!("an embedded entry is labelled {other:?}"),
        })
        .collect();
    assert_eq!(
        listed,
        [
            (BridgeCoverKey::Embedded { hash: front_hash }, BridgeCoverImageType::Front, 2),
            (BridgeCoverKey::Embedded { hash: back_hash.clone() }, BridgeCoverImageType::Back, 1),
        ]
    );
    assert_eq!(
        embedded[1].image,
        BridgeCoverImageSource::Embedded { candidate_key: key.into(), hash: back_hash.clone() }
    );
    assert_eq!(
        gallery.shown.map(|shown| shown.picture.key),
        Some(BridgeCoverKey::Embedded { hash: back_hash })
    );
}

/// The picker marks the draft's chosen cover and no other, and a write that
/// chooses another moves the mark.
#[tokio::test]
async fn a_picker_marks_the_draft_s_chosen_cover() {
    let (store, temp) = library().await;
    let tables = ImportTables::new(store.clone());
    let root = temp.path().join("watched");
    let TaggedCandidate { key, content_hash, front_hash, .. } =
        scanned_tagged_candidate_choosing_its_back_picture(&store, &root).await;
    let marks = |gallery: BridgeCoverGallery| {
        covers(&gallery, |kind| *kind == BridgeGalleryGroupKind::Embedded)
            .iter()
            .map(|cover| cover.choice == BridgeCoverChoice::Cover)
            .collect::<Vec<_>>()
    };

    let chosen_back = marks(read(&store, &key, None).await);
    let state = tables.load_import_candidate_state(&content_hash).await.unwrap();
    let as_read = bae_import::CandidateAsRead {
        content_hash,
        file_edit_revision: 0,
        metadata_revision: state.expect("the candidate is stored").metadata_revision,
    };
    let front = bae_import::cover_art::PreparedCover::Embedded(front_hash);
    tables.set_prepared_cover(&key, &as_read, &front).await.unwrap();
    let chosen_front = marks(read(&store, &key, None).await);

    assert_eq!(chosen_back, [false, true]);
    assert_eq!(chosen_front, [true, false]);
}

/// The covers a fetch stored for the candidate's link are listed first, in
/// the order offered, and the picker still shows the draft's chosen cover.
#[tokio::test]
async fn a_picker_lists_the_fetched_covers_first_and_shows_the_chosen_one() {
    let (store, temp) = library().await;
    let root = temp.path().join("watched");
    let tagged = scanned_tagged_candidate_choosing_its_back_picture(&store, &root).await;
    let (front, back) = ("https://images.example/front.jpg", "https://images.example/back.jpg");
    store_fetched_covers(&store, &tagged.content_hash, &[front, back]).await;

    let gallery = read(&store, &tagged.key, None).await;

    assert_eq!(gallery.fetch, BridgeCoverFetch::Linked);
    let catalog = covers(&gallery, |kind| matches!(kind, BridgeGalleryGroupKind::Catalog { .. }));
    assert_eq!(
        catalog.into_iter().map(|cover| cover.key).collect::<Vec<_>>(),
        [front, back].map(|url| BridgeCoverKey::Remote { url: url.to_string() })
    );
    assert!(matches!(gallery.groups[0].kind, BridgeGalleryGroupKind::Catalog { .. }));
    let shown = gallery.shown.expect("the picker has covers");
    assert_eq!(shown.picture.key, BridgeCoverKey::Embedded { hash: tagged.back_hash });
    assert_eq!(shown.total, 4);
}

/// The picker reads only its candidate's rows, so coven reruns its query for
/// a fetch of that candidate's covers and for no write of another folder.
#[tokio::test]
async fn another_folder_s_scan_leaves_the_picker_s_query_unmarked() {
    let (store, temp) = library().await;
    let tables = ImportTables::new(store.clone());
    let root = temp.path().join("watched");
    let shown = scanned_tagged_candidate_choosing_its_back_picture(&store, &root).await;
    let mut live = subscribe_cover_gallery(&store);
    let asked =
        Some(BridgeCoverGalleryRequest { candidate_key: shown.key.clone().into(), focus: None });
    live.requests().set(asked.clone()).unwrap();
    while live.next_inline().await.expect("the query stays open").request != asked {}

    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    let other = candidate(&root, "Other", &["cover.jpg"]);
    tables.save_folder_scan_item(&root, generation, &ScanItem::Valid(other)).await.unwrap();
    assert!(!live.is_marked_for_rerun(), "another folder's writes reached no row of the picker");

    store_fetched_covers(&store, &shown.content_hash, &[]).await;
    assert!(live.is_marked_for_rerun(), "a fetch of the candidate's covers changes what it reads");
}

/// A folder's image file as the picker lists it, the candidate's own cover or
/// not.
fn listed_file(file_id: &str, is_cover: bool) -> BridgeGalleryCover {
    BridgeGalleryCover {
        key: BridgeCoverKey::File { file_id: file_id.to_string() },
        image: BridgeCoverImageSource::Remote {
            image: BridgeRemoteImageSet { url: file_id.to_string(), downscaled: Vec::new() },
        },
        label: BridgeCoverItemLabel::File { name: file_id.to_string() },
        choice: BridgeCoverChoice::of(
            is_cover,
            BridgeCoverSelection::ReleaseImage { file_id: file_id.to_string() },
        ),
    }
}

fn file_group(pictures: Vec<BridgeGalleryCover>) -> BridgeCoverGroup {
    BridgeCoverGroup {
        kind: BridgeGalleryGroupKind::ReleaseFiles,
        count: pictures.len() as u32,
        pictures,
    }
}

#[test]
fn a_picker_with_no_focus_shows_the_candidate_s_cover() {
    let groups = [file_group(vec![listed_file("front", false), listed_file("back", true)])];
    let shown = BridgeCoverShown::of(&groups, 2, None).unwrap();
    assert_eq!((shown.picture, shown.position), (listed_file("back", true), 1));
}

#[test]
fn a_lone_cover_of_a_picker_has_no_neighbours() {
    let groups = [file_group(vec![listed_file("front", true)])];
    assert_eq!(BridgeCoverShown::of(&groups, 1, None).unwrap().neighbours, None);
}
