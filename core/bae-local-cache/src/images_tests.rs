use super::*;
use bae_catalogs::remote_image::RemoteImageFailure;
use bae_catalogs::test_image_host::{cover_png, RemoteImageHost};

/// A test store of the local cache's part, which the returned folder holds.
async fn test_store() -> (Store, bae_util::test_files::TestFolder) {
    bae_store::test_fixtures::temp_db(crate::TEST_SCHEMA).await
}

/// A cache over a temporary folder whose rows `store` holds and whose
/// downloads go to `host`.
fn cache_of(host: &RemoteImageHost, store: Store) -> RemoteImageCache {
    RemoteImageCache::for_test(
        host.route(Http::for_test()),
        store,
        bae_diagnostics::Diagnostics::noop(),
    )
}

/// The folder a `for_test` cache keeps its files in.
fn owned_folder(cache: &RemoteImageCache) -> &bae_util::test_files::TestFolder {
    cache._owned_dir.as_deref().expect("a cache made by `for_test` owns its folder")
}

/// How many rows the cache holds of the image kind, and the sum of their bytes.
async fn held(store: &Store) -> (u64, u64) {
    crate::entries::held(store, Kind::Image).await
}

fn image(byte: u8) -> DiskImageEntry {
    DiskImageEntry::Image(RemoteImage { bytes: vec![byte; 400], content_type: ContentType::Jpeg })
}

#[tokio::test]
async fn a_refused_replacement_keeps_the_previous_image() {
    let (store, store_dir) = test_store().await;
    crate::entries::refuse_image_removal_for_test(store_dir.path()).await;
    let directory = bae_util::test_files::TestFolder::new();
    let disk = DiskImageCache::new(
        directory.path().to_path_buf(),
        REMOTE_IMAGE_DISK_BUDGET,
        store,
        Diagnostics::noop(),
    );
    let url = "https://images.example/cover.jpg";
    disk.put(url, image(0x11)).await.unwrap();

    disk.put(url, image(0x22)).await.unwrap();

    let kept = disk.get(url).await.unwrap().unwrap().into_image().unwrap();
    assert_eq!(kept.bytes, vec![0x11; 400]);
}

#[tokio::test]
async fn a_second_read_uses_the_stored_image() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let (store, _store_dir) = test_store().await;
    let cache = cache_of(&host, store);

    let first = cache.fetch_required(&url).await.unwrap();
    let second = cache.fetch_required(&url).await.unwrap();

    assert_eq!(first.bytes, cover_png());
    assert_eq!(second.bytes, cover_png());
    assert_eq!(host.requests("/cover.png"), 1);
}

#[tokio::test]
async fn a_downloaded_image_survives_a_new_cache_over_the_same_directory() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let directory = bae_util::test_files::TestFolder::new();
    let (store, _store_dir) = test_store().await;
    let open = || {
        RemoteImageCache::in_dir(
            host.route(Http::for_test()),
            store.clone(),
            directory.path().to_path_buf(),
            REMOTE_IMAGE_DISK_BUDGET,
            bae_diagnostics::Diagnostics::noop(),
        )
    };

    let first_cache = open();
    assert_eq!(first_cache.fetch_required(&url).await.unwrap().bytes, cover_png());
    drop(first_cache);

    let second_cache = open();
    assert_eq!(second_cache.fetch_required(&url).await.unwrap().bytes, cover_png());
    assert_eq!(host.requests("/cover.png"), 1, "the second cache reads the stored image");
}

/// A write over the budget deletes the least recently used rows, a read
/// counting as a use, and removes their files.
#[tokio::test]
async fn a_write_over_the_budget_evicts_the_least_recently_used_entry() {
    let directory = bae_util::test_files::TestFolder::new();
    let (store, _store_dir) = test_store().await;
    let diagnostics = bae_diagnostics::Diagnostics::noop();
    let unlimited = DiskImageCache::new(
        directory.path().to_path_buf(),
        REMOTE_IMAGE_DISK_BUDGET,
        store.clone(),
        diagnostics.clone(),
    );
    unlimited.put("https://host/a", image(0x11)).await.unwrap();
    let (_, entry_size) = held(&store).await;
    assert_eq!(
        entry_size,
        directory.metadata(file_for("https://host/a")).len(),
        "the row holds the file's size"
    );

    let bounded = DiskImageCache::new(
        directory.path().to_path_buf(),
        entry_size * 2,
        store.clone(),
        diagnostics,
    );
    bounded.put("https://host/b", image(0x22)).await.unwrap();
    assert!(bounded.get("https://host/a").await.unwrap().is_some());
    bounded.put("https://host/c", image(0x33)).await.unwrap();

    assert!(bounded.get("https://host/a").await.unwrap().is_some());
    assert!(bounded.get("https://host/b").await.unwrap().is_none());
    assert!(bounded.get("https://host/c").await.unwrap().is_some());
    assert!(!directory.exists(file_for("https://host/b")), "b's file is removed");
    assert_eq!(held(&store).await, (2, entry_size * 2));
}

#[tokio::test]
async fn concurrent_reads_of_one_url_share_the_download() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let (store, _store_dir) = test_store().await;
    let cache = cache_of(&host, store);

    let (first, second) = tokio::join!(cache.fetch_required(&url), cache.fetch_required(&url));

    assert_eq!(first.unwrap().bytes, cover_png());
    assert_eq!(second.unwrap().bytes, cover_png());
    assert_eq!(host.requests("/cover.png"), 1, "one URL has one in-flight download");
}

/// Callers waiting on a download take its answer where the disk keeps none,
/// as for a picture that alone is past the budget.
#[tokio::test]
async fn concurrent_reads_share_a_download_the_disk_does_not_keep() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let directory = bae_util::test_files::TestFolder::new();
    let (store, _store_dir) = test_store().await;
    let cache = RemoteImageCache::in_dir(
        host.route(Http::for_test()),
        store.clone(),
        directory.path().to_path_buf(),
        1,
        Diagnostics::noop(),
    );

    let (first, second) = tokio::join!(cache.fetch_required(&url), cache.fetch_required(&url));

    assert_eq!(first.unwrap().bytes, cover_png());
    assert_eq!(second.unwrap().bytes, cover_png());
    assert_eq!(held(&store).await, (0, 0), "the disk keeps no picture past the budget");
    assert_eq!(host.requests("/cover.png"), 1);
}

#[tokio::test]
async fn no_image_answer_is_stored() {
    let host = RemoteImageHost::start().await;
    let url = host.fail_image("/missing.png", 404);
    let (store, _store_dir) = test_store().await;
    let cache = cache_of(&host, store);

    assert!(cache.fetch(&url).await.unwrap().is_none());
    assert!(cache.fetch(&url).await.unwrap().is_none());
    assert_eq!(host.requests("/missing.png"), 1);
}

/// An address its host serves no image at, where one is required, is that
/// answer: no image there, not a status the host never sent.
#[tokio::test]
async fn required_missing_artwork_is_no_image() {
    let host = RemoteImageHost::start().await;
    let url = host.fail_image("/missing.png", 404);
    let (store, _store_dir) = test_store().await;
    let cache = cache_of(&host, store);

    let error = cache.fetch_required(&url).await.unwrap_err();

    assert!(
        matches!(&error, ImageCacheError::Image(RemoteImageError {
            failure: RemoteImageFailure::NoImage { url: missing },
            ..
        }) if *missing == url),
        "{error}"
    );
}

/// Each write keeps a row with its file's size, and a clear deletes the rows
/// and the files.
#[tokio::test]
async fn the_cache_keeps_a_row_for_each_file_and_a_clear_deletes_both() {
    let (store, _store_dir) = test_store().await;
    let cache = RemoteImageCache::for_test(
        Http::for_test(),
        store.clone(),
        bae_diagnostics::Diagnostics::noop(),
    );
    assert_eq!(held(&store).await, (0, 0));

    cache.put_for_test("https://host/a", &[0x11; 400]).await;
    let (rows, bytes) = held(&store).await;
    assert_eq!(rows, 1);
    assert!(bytes > 400, "the file and its header: {bytes}");

    cache.clear().await.unwrap();
    assert_eq!(held(&store).await, (0, 0));
    assert!(!owned_folder(&cache).exists(cache.disk.entries.dir()), "the clear removes the folder");

    cache.put_for_test("https://host/b", &[0x22; 100]).await;
    assert_eq!(held(&store).await.0, 1, "the cache takes writes after a clear");
}

#[tokio::test]
async fn clearing_a_cache_that_was_never_written_is_fine() {
    let directory = bae_util::test_files::TestFolder::new();
    let (store, _store_dir) = test_store().await;
    let cache = RemoteImageCache::in_dir(
        Http::for_test(),
        store.clone(),
        directory.path().join("not-made-yet"),
        REMOTE_IMAGE_DISK_BUDGET,
        bae_diagnostics::Diagnostics::noop(),
    );
    cache.clear().await.unwrap();
    assert_eq!(held(&store).await, (0, 0));
}

/// A file no row names, as a crash between writing a file and its row
/// leaves, is not an answer: the next fetch downloads the image again and
/// records the file.
#[tokio::test]
async fn a_file_no_row_names_is_fetched_again_and_recorded() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let (store, _store_dir) = test_store().await;
    let cache = cache_of(&host, store.clone());
    let path = cache.disk.entries.dir().join(file_for(&url));
    owned_folder(&cache).write(&path, b"none\n");

    assert_eq!(cache.fetch_required(&url).await.unwrap().bytes, cover_png());

    assert_eq!(host.requests("/cover.png"), 1);
    assert_eq!(held(&store).await, (1, owned_folder(&cache).metadata(&path).len()));
}

/// A row whose file something other than bae removed is deleted when a read
/// finds the file gone, and the next fetch downloads the image again.
#[tokio::test]
async fn a_row_whose_file_is_gone_is_deleted_and_the_image_fetched_again() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let (store, _store_dir) = test_store().await;
    let cache = cache_of(&host, store.clone());
    cache.fetch_required(&url).await.unwrap();
    owned_folder(&cache).remove(cache.disk.entries.dir().join(file_for(&url)));

    assert!(cache.disk.get(&url).await.unwrap().is_none());
    assert_eq!(held(&store).await, (0, 0));
    assert_eq!(cache.fetch_required(&url).await.unwrap().bytes, cover_png());
    assert_eq!(host.requests("/cover.png"), 2);
}

#[cfg(unix)]
#[tokio::test]
async fn a_failed_image_update_leaves_no_row_for_a_removed_file() {
    let host = RemoteImageHost::start().await;
    let url = host.serve_image("/cover.png", cover_png());
    let directory = bae_util::test_files::TestFolder::new();
    let (store, _store_dir) = test_store().await;
    let diagnostics = Diagnostics::noop();
    let disk = DiskImageCache::new(
        directory.path().to_path_buf(),
        REMOTE_IMAGE_DISK_BUDGET,
        store.clone(),
        diagnostics.clone(),
    );
    disk.put(&url, image(0x11)).await.unwrap();
    let path = directory.join(file_for(&url));
    directory.remove(&path);
    directory.symlink(&path, &path);

    // The cyclic link fails the read. The oversized budget fails the row write.
    let cache = RemoteImageCache::in_dir(
        host.route(Http::for_test()),
        store.clone(),
        directory.path().to_path_buf(),
        u64::MAX,
        diagnostics,
    );
    assert_eq!(cache.fetch_required(&url).await.unwrap().bytes, cover_png());

    assert_eq!(host.requests("/cover.png"), 1);
    assert_eq!(held(&store).await, (0, 0));
    assert!(!directory.exists(&path));
}

/// The download of an address no request can be made of is a bug, reported
/// once; a refusal, a lost connection and an address with no image are not.
#[tokio::test]
async fn a_download_that_cannot_be_asked_for_is_reported_once() {
    let bugs = Arc::new(bae_diagnostics::RecordingBugReporter::default());
    let diagnostics = bae_diagnostics::Diagnostics::noop().reporting_bugs_to(bugs.clone());
    let host = RemoteImageHost::start().await;
    let refused = host.fail_image("/refused.png", 400);
    let missing = host.fail_image("/missing.png", 404);
    let (store, _store_dir) = test_store().await;
    let cache = RemoteImageCache::for_test(
        host.route(Http::for_test()),
        store.clone(),
        diagnostics.clone(),
    );
    let unreached = RemoteImageCache::for_test(Http::for_test(), store, diagnostics);

    assert!(cache.fetch(&refused).await.is_err());
    assert!(cache.fetch(&missing).await.unwrap().is_none());
    assert!(unreached.fetch("https://images.example/front").await.is_err());
    assert_eq!(bugs.reports(), []);

    assert!(cache.fetch("not a URL").await.is_err());
    let operations: Vec<_> = bugs.reports().into_iter().map(|(operation, _)| operation).collect();
    assert_eq!(operations, ["Picture download"]);
}

/// A host that answers one request with `body`'s length and its first half,
/// then the rest once the returned sender says so, and answers no second
/// request. Returns its origin.
async fn half_sending_host(body: Vec<u8>) -> (String, tokio::sync::oneshot::Sender<()>) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());
    let (release, released) = tokio::sync::oneshot::channel();
    bae_util::test_spawn::task(async move {
        let (mut stream, _) = listener.accept().await.unwrap();
        let mut request = [0u8; 4096];
        assert!(stream.read(&mut request).await.unwrap() > 0);
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nContent-Length: {}\r\n\
             Connection: close\r\n\r\n",
            body.len()
        );
        let (first, rest) = body.split_at(body.len() / 2);
        stream.write_all(head.as_bytes()).await.unwrap();
        stream.write_all(first).await.unwrap();
        released.await.unwrap();
        stream.write_all(rest).await.unwrap();
    });
    (origin, release)
}

/// Every caller of one address waits on one download, whose share goes to
/// whoever follows the address, and goes away as the download ends.
#[tokio::test]
async fn a_load_that_joins_a_download_shows_its_share() {
    let body = cover_png();
    let half = (body.len() / 2) as f64 / body.len() as f64;
    let (origin, release) = half_sending_host(body.clone()).await;
    let (store, _store_dir) = test_store().await;
    let cache = RemoteImageCache::for_test(
        Http::for_test().serve(bae_catalogs::test_image_host::TEST_IMAGE_HOST, &origin),
        store,
        Diagnostics::noop(),
    );
    let url = format!("https://{}/cover.png", bae_catalogs::test_image_host::TEST_IMAGE_HOST);
    let mut share = cache.watch_download(&url);
    assert_eq!(share.share(), None);

    let following = async {
        while share.share() != Some(half) {
            share.changed().await.unwrap();
        }
        release.send(()).unwrap();
    };
    let (first, joined, ()) =
        tokio::join!(cache.fetch_required(&url), cache.fetch_required(&url), following);

    assert_eq!(first.unwrap().bytes, body);
    assert_eq!(joined.unwrap().bytes, body);
    assert_eq!(share.share(), None);
}
