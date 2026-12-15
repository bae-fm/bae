//! A candidate's folder images as its lightbox shows them: the image asked
//! for, the first when the folder holds no image by that id, and the images
//! before and after it.

use super::subscribe_folder_images;
use crate::types::{BridgeFolderImageNeighbors, BridgeFolderImages, BridgeFolderImagesRequest};
use bae_import::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, ScanItem, ScannedFile,
};
use bae_import::tables::ImportTables;
use bae_import::{FolderCandidate, RelativeFolder, ReleaseFileScope};
use bae_util::test_channels::HANG_GUARD;

/// A scanned candidate whose folder holds `images`: its store, its key and the
/// folder that holds the library.
async fn folder_with(images: &[&str]) -> (bae_store::Store, Vec<u8>, impl Sized) {
    let (store, temp, _bugs) =
        bae_store::test_fixtures::temp_db_hearing_bugs(bae_app_base::SCHEMA).await;
    let tables = ImportTables::new(store.clone());
    let root = temp.path().join("watched");
    let folder = root.join("Album");
    let files = images
        .iter()
        .map(|name| CandidateFile {
            file: ScannedFile::new(folder.join(name), name.to_string(), 1_000, 1),
            role: FileRole::Artwork,
        })
        .collect();
    let candidate = FolderCandidate {
        path: folder.clone(),
        file_root: folder,
        name: "Album".to_string(),
        files: CategorizedFiles { files, parts: Vec::new() },
        watched_folder_path: root.clone(),
        scope: ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: RelativeFolder::test("Album"),
        grouping: None,
    };
    let key = candidate.key();
    tables.add_watched_import_folder(&root).await.unwrap();
    let generation = tables.begin_folder_scan(&root, bae_import::VolumeKind::Local).await.unwrap();
    tables.save_folder_scan_item(&root, generation, &ScanItem::Valid(candidate)).await.unwrap();
    tables.finish_folder_scan(&root, generation, None).await.unwrap();
    (store, key.into(), temp)
}

/// The images the lightbox of `key` shows now, asked to show `focus`.
async fn read(store: &bae_store::Store, key: &[u8], focus: Option<&str>) -> BridgeFolderImages {
    let asked = Some(BridgeFolderImagesRequest {
        candidate_key: key.to_vec(),
        focus: focus.map(str::to_string),
    });
    let mut live = subscribe_folder_images(store);
    live.requests().set(asked.clone()).unwrap();
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let event = live.next_inline().await.expect("the query stays open");
            if event.request == asked {
                break event.result.unwrap().expect("the live query answers the request");
            }
        }
    })
    .await
    .expect("the request delivers")
}

/// The shown image's file id and the file ids before and after it.
fn shown(images: &BridgeFolderImages) -> (String, Option<(String, String)>) {
    let focus = images.focus.clone().expect("a folder with images shows one");
    (
        focus.image.file_id,
        focus.neighbors.map(|BridgeFolderImageNeighbors { previous, next }| (previous, next)),
    )
}

/// The lightbox shows the image asked for, between the images before and
/// after it, and wraps around the ends of the folder's images.
#[tokio::test]
async fn the_lightbox_shows_the_image_asked_for_between_its_neighbors() {
    let (store, key, _temp) = folder_with(&["back.jpg", "cover.jpg", "inlay.png"]).await;
    let middle = read(&store, &key, Some("cover.jpg")).await;
    let last = read(&store, &key, Some("inlay.png")).await;

    assert_eq!(
        middle.images.iter().map(|image| image.file_id.as_str()).collect::<Vec<_>>(),
        ["back.jpg", "cover.jpg", "inlay.png"]
    );
    assert_eq!(
        shown(&middle),
        ("cover.jpg".to_string(), Some(("back.jpg".to_string(), "inlay.png".to_string())))
    );
    assert_eq!(
        shown(&last),
        ("inlay.png".to_string(), Some(("cover.jpg".to_string(), "back.jpg".to_string())))
    );
}

/// The lightbox shows the first image when the folder has none by the id
/// asked for.
#[tokio::test]
async fn the_lightbox_falls_back_to_the_first_image() {
    let (store, key, _temp) = folder_with(&["back.jpg", "cover.jpg"]).await;
    assert_eq!(
        shown(&read(&store, &key, Some("gone.jpg")).await),
        ("back.jpg".to_string(), Some(("cover.jpg".to_string(), "cover.jpg".to_string())))
    );
}

/// A folder's only image has no image before or after it.
#[tokio::test]
async fn a_lone_image_has_no_neighbors() {
    let (store, key, _temp) = folder_with(&["cover.jpg"]).await;
    assert_eq!(shown(&read(&store, &key, None).await), ("cover.jpg".to_string(), None));
}

/// The lightbox of a folder with no image shows none.
#[tokio::test]
async fn the_lightbox_of_a_folder_with_no_image_shows_none() {
    let (store, key, _temp) = folder_with(&[]).await;
    let empty = read(&store, &key, None).await;
    assert_eq!((empty.images.len(), empty.focus), (0, None));
}
