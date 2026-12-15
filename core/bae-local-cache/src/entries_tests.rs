use super::*;

const PYRAMID: Pyramid = Pyramid { width: 700, height: 300, format: CopyFormat::Jpeg };
const TILES: Kept = Kept::Tiles(PYRAMID);

/// A test store of the local cache's part, which the returned folder holds.
async fn test_store() -> (Store, bae_util::test_files::TestFolder) {
    bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await
}

/// Keep `kept` as `name`, of `bytes`, under `budget`; the names whose rows
/// the keep deleted.
async fn keep_in(
    store: &Store,
    budget: u64,
    name: &'static str,
    bytes: u64,
    kept: Kept,
) -> Vec<String> {
    store.call(move |sql| keep(sql, budget, name, bytes, &kept)).await.unwrap()
}

/// A tile folder and a catalog image can have the same name, and each is the
/// row of its own kind.
#[tokio::test]
async fn a_tile_folder_and_an_image_share_a_name() {
    let (store, _store_dir) = test_store().await;

    keep_in(&store, 1000, "same", 80, TILES).await;
    keep_in(&store, 1000, "same", 30, Kept::Image).await;

    assert_eq!(held(&store, Kind::Tiles).await, (1, 80));
    assert_eq!(held(&store, Kind::Image).await, (1, 30));
    let pyramid = store.read(|sql| tile_pyramid(&sql, "same".to_string())).await.unwrap();
    assert_eq!(pyramid, Some(PYRAMID));
}

/// An image's keep over its budget evicts the oldest image, and leaves the
/// tiles, which are older still.
#[tokio::test]
async fn an_image_over_its_budget_evicts_only_images() {
    let (store, _store_dir) = test_store().await;
    keep_in(&store, 100, "tiles", 80, TILES).await;
    keep_in(&store, 100, "older", 80, Kept::Image).await;

    let evicted = keep_in(&store, 100, "newer", 80, Kept::Image).await;

    assert_eq!(evicted, ["older"]);
    assert_eq!(held(&store, Kind::Tiles).await, (1, 80));
    assert_eq!(held(&store, Kind::Image).await, (1, 80));
}

/// A tile folder's keep over its budget evicts the oldest tile folder, and
/// leaves the images, which are older still.
#[tokio::test]
async fn tiles_over_their_budget_evict_only_tiles() {
    let (store, _store_dir) = test_store().await;
    keep_in(&store, 100, "image", 80, Kept::Image).await;
    keep_in(&store, 100, "older", 80, TILES).await;

    let evicted = keep_in(&store, 100, "newer", 80, TILES).await;

    assert_eq!(evicted, ["older"]);
    assert_eq!(held(&store, Kind::Image).await, (1, 80));
    assert_eq!(held(&store, Kind::Tiles).await, (1, 80));
}

/// Clearing one kind deletes its rows and its folder, and leaves the other
/// kind's rows.
#[tokio::test]
async fn clearing_one_kind_leaves_the_other() {
    let (store, _store_dir) = test_store().await;
    let folder = bae_util::test_files::TestFolder::new();
    let images =
        Entries::new(folder.join("images"), Kind::Image, 1000, store.clone(), Diagnostics::noop());
    folder.write(folder.join("images").join("same"), b"none\n");
    keep_in(&store, 1000, "same", 5, Kept::Image).await;
    keep_in(&store, 1000, "same", 80, TILES).await;

    images.clear().await.unwrap();

    assert_eq!(held(&store, Kind::Image).await, (0, 0));
    assert!(!folder.exists("images"));
    assert_eq!(held(&store, Kind::Tiles).await, (1, 80));
}
