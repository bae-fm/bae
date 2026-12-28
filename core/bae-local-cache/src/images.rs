//! The image kind of the local cache: the bounded cache every surface reads
//! catalog images through, one answer per address in a file on disk, one row
//! per file in `cached_entry`, and one download shared by every caller asking
//! for an address at once.

use crate::entries::{Entries, Kept, Kind};
use bae_catalogs::person_fill::PictureImages;
use bae_catalogs::remote_image::{
    send_image_request, ImageResponse, RemoteImage, RemoteImageError,
};
use bae_diagnostics::{error_kind, Diagnostics, ErrorFields, TypedError};
use bae_store::{DbError, Store};
use bae_util::content_type::ContentType;
use bae_util::http::Http;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tracing::{debug, warn};

/// Encoded provider images retained across launches.
const REMOTE_IMAGE_DISK_BUDGET: u64 = 128 * 1024 * 1024;

/// Why the cache could not give a catalog image: the host's answer, or the
/// cache's own disk or table.
#[derive(thiserror::Error)]
pub enum ImageCacheError {
    #[error(transparent)]
    Image(#[from] RemoteImageError),

    /// The blocking task that reads or writes the disk cache did not report
    /// back: it panicked, a bug the cache has already reported, or the
    /// runtime is shutting down under it.
    #[error("{0}")]
    Task(coven::task::TaskFailed),

    /// The library's database failed to read or write the cache's row for
    /// an address.
    #[error("the image cache's table failed: {0}")]
    Store(DbError),
}

impl TypedError for ImageCacheError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, ImageCacheError { Image, Task, Store }));
        match self {
            Self::Image(error) => error.record(fields),
            Self::Task(failed) => failed.record(fields),
            Self::Store(error) => error.record(fields),
        }
    }
}

impl std::fmt::Debug for ImageCacheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        bae_util::error_text::debug_as_text(f, "ImageCacheError", self)
    }
}

impl ImageCacheError {
    /// The class a surface words a catalog's image that could not be had in.
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        match self {
            Self::Image(error) => error.category(),
            Self::Task(_) | Self::Store(_) => bae_diagnostics::UiErrorCategory::Internal,
        }
    }
}

/// The durable answer for one provider URL.
#[derive(Debug, Clone)]
enum DiskImageEntry {
    Image(RemoteImage),
    Nothing,
}

/// A bounded disk cache for provider images, with a row of the image kind in
/// `cached_entry` for each file.
///
/// The SHA-256 filename turns an arbitrary URL into one safe path. The file's
/// first line records either an image's content type or that the URL serves no
/// image. A read finds an answer only through its row, and marks the row as
/// the most recently used. A write evicts the least recently used rows until
/// the rows' bytes are within the budget.
///
/// The cache writes a file before its row, and deletes a row before it
/// replaces or removes its file.
/// A failure or a crash between the two steps leaves a file that no row
/// names: it takes space, no read finds it, and a later write of its address
/// or Clear Cache replaces or removes it. No row names a file the cache
/// hasn't written or has removed.
struct DiskImageCache {
    entries: Entries,
}

impl DiskImageCache {
    fn new(dir: PathBuf, budget: u64, store: Store, diagnostics: Diagnostics) -> Self {
        Self { entries: Entries::new(dir, Kind::Image, budget, store, diagnostics) }
    }

    /// The answer the cache keeps for `url`, marked as the most recently
    /// used; none when it keeps none.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: the catalog image cache, files bae keeps itself, which coven does not own"
    )]
    async fn get(&self, url: &str) -> Result<Option<DiskImageEntry>, ImageCacheError> {
        let _changing = self.entries.changing().await;
        let file = file_for(url);
        if !self.entries.mark_used(&file).await.map_err(ImageCacheError::Store)? {
            return Ok(None);
        }
        let read = {
            let file = file.clone();
            self.entries
                .on_disk("read the remote image cache", move |dir| std::fs::read(dir.join(file)))
                .await
                .map_err(ImageCacheError::Task)?
        };
        let raw = match read {
            Ok(raw) => raw,
            // Something other than bae removed the file.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                self.discard(&file, "its file is gone").await?;
                return Ok(None);
            }
            Err(error) => {
                self.discard(&file, &error.to_string()).await?;
                return Ok(None);
            }
        };
        match DiskImageEntry::parse(raw) {
            Ok(entry) => Ok(Some(entry)),
            Err(reason) => {
                self.discard(&file, &reason).await?;
                Ok(None)
            }
        }
    }

    /// Keep `entry` as the answer for `url`, then evict the least recently
    /// used answers until the rows' bytes fit the budget. A file or row the
    /// cache can't write only means it doesn't keep the answer, so the
    /// failure is logged; a panic in the file work fails the caller.
    async fn put(&self, url: &str, entry: DiskImageEntry) -> Result<(), ImageCacheError> {
        let _changing = self.entries.changing().await;
        let file = file_for(url);
        if let Err(error) = self.entries.forget(&file).await {
            warn!("Could not replace the cached image answer from {url}: {error}");
            return Ok(());
        }
        let written = {
            let file = file.clone();
            self.entries
                .on_disk("write the remote image cache", move |dir| {
                    write_file(dir, &dir.join(file), &entry)
                })
                .await
                .map_err(ImageCacheError::Task)?
        };
        let bytes = match written {
            Ok(bytes) => bytes,
            Err(error) => {
                warn!("Could not cache the image answer from {url}: {error}");
                return Ok(());
            }
        };
        let evicted = match self.entries.keep(&file, bytes, Kept::Image).await {
            Ok(evicted) => evicted,
            Err(error) => {
                warn!("Could not record the cached image answer from {url}: {error}");
                return self.remove_files(vec![file]).await;
            }
        };
        if !evicted.is_empty() {
            debug!(
                removed = evicted.len(),
                budget = self.entries.budget(),
                "Evicted remote image cache entries"
            );
            self.remove_files(evicted).await?;
        }
        Ok(())
    }

    /// Delete the row of a cache file that cannot be read back as an entry,
    /// then the file; the caller then has nothing cached and fetches the
    /// image again. The caller holds the change lock for the read and discard.
    async fn discard(&self, file: &str, reason: &str) -> Result<(), ImageCacheError> {
        warn!("Discarding the cached image {file}: {reason}");
        self.entries.forget(file).await.map_err(ImageCacheError::Store)?;
        self.remove_files(vec![file.to_string()]).await
    }

    /// Remove `files`, whose rows are gone.
    async fn remove_files(&self, files: Vec<String>) -> Result<(), ImageCacheError> {
        self.entries.remove(files).await.map_err(ImageCacheError::Task)
    }
}

/// The name of the file that holds the answer for `url`.
fn file_for(url: &str) -> String {
    bae_util::fs::hash_bytes(url.as_bytes())
}

/// Write `entry` to `path` in `dir` through a spool file that replaces it
/// whole, and return the file's size.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: the catalog image cache, files bae keeps itself, which coven does not own"
)]
fn write_file(dir: &Path, path: &Path, entry: &DiskImageEntry) -> std::io::Result<u64> {
    use std::io::Write;

    std::fs::create_dir_all(dir)?;
    let spool = tempfile::NamedTempFile::new_in(dir)?;
    {
        let mut file = spool.as_file();
        match entry {
            DiskImageEntry::Image(image) => {
                file.write_all(b"image ")?;
                file.write_all(image.content_type.as_str().as_bytes())?;
                file.write_all(b"\n")?;
                file.write_all(&image.bytes)?;
            }
            DiskImageEntry::Nothing => file.write_all(b"none\n")?,
        }
        file.flush()?;
    }
    let bytes = spool.as_file().metadata()?.len();
    spool.persist(path).map_err(|error| error.error)?;
    Ok(bytes)
}

type InFlightImages = HashMap<String, Arc<tokio::sync::OnceCell<Option<RemoteImage>>>>;

/// A bounded persistent cache plus one entry for every active download.
///
/// Provider URLs identify static content for bae's use. Completed answers live
/// only on disk; the in-memory map exists to make concurrent callers share the
/// same request and is cleared when that request completes. File work runs on
/// Tokio's blocking pool rather than its async workers.
#[derive(Clone)]
pub struct RemoteImageCache {
    http: Http,
    in_flight: Arc<Mutex<InFlightImages>>,
    disk: Arc<DiskImageCache>,
    /// Hears of a download that fails on a fault in bae's own code.
    diagnostics: Diagnostics,
    #[cfg(any(test, feature = "test-utils"))]
    _owned_dir: Option<Arc<bae_util::test_files::TestFolder>>,
}

impl RemoteImageCache {
    /// The cache of the library at `library_path`, whose rows `store` holds.
    pub fn new(
        library_path: &std::path::Path,
        http: Http,
        store: Store,
        diagnostics: Diagnostics,
    ) -> Self {
        Self::in_dir(
            http,
            store,
            library_path.join("cache").join("remote-images-v2"),
            REMOTE_IMAGE_DISK_BUDGET,
            diagnostics,
        )
    }

    /// A cache over a temporary folder, whose rows `store` holds.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn for_test(http: Http, store: Store, diagnostics: Diagnostics) -> Self {
        let directory = bae_util::test_files::TestFolder::new();
        let mut cache = Self::in_dir(
            http,
            store,
            directory.path().to_path_buf(),
            REMOTE_IMAGE_DISK_BUDGET,
            diagnostics,
        );
        cache._owned_dir = Some(Arc::new(directory));
        cache
    }

    fn in_dir(
        http: Http,
        store: Store,
        dir: PathBuf,
        budget: u64,
        diagnostics: Diagnostics,
    ) -> Self {
        Self {
            http,
            in_flight: Arc::new(Mutex::new(HashMap::new())),
            disk: Arc::new(DiskImageCache::new(dir, budget, store, diagnostics.clone())),
            diagnostics,
            #[cfg(any(test, feature = "test-utils"))]
            _owned_dir: None,
        }
    }

    /// Fetch a provider URL from the bounded disk cache or its host.
    pub async fn fetch(&self, url: &str) -> Result<Option<RemoteImage>, ImageCacheError> {
        if let Some(entry) = self.disk.get(url).await? {
            return Ok(entry.into_image());
        }

        let active = {
            let mut in_flight =
                self.in_flight.lock().expect("remote image in-flight mutex poisoned");
            in_flight
                .entry(url.to_string())
                .or_insert_with(|| Arc::new(tokio::sync::OnceCell::new()))
                .clone()
        };
        let http = self.http.clone();
        let diagnostics = self.diagnostics.clone();
        let disk = Arc::clone(&self.disk);
        let owned_url = url.to_string();

        let result = active
            .get_or_try_init(|| async {
                if let Some(entry) = disk.get(&owned_url).await? {
                    return Ok::<Option<RemoteImage>, ImageCacheError>(entry.into_image());
                }

                debug!("Downloading remote image from {owned_url}");
                const OPERATION: &str = "Picture download";
                let answer = send_image_request(&http, &owned_url, OPERATION)
                    .await
                    .inspect_err(|error| error.report_own_fault(OPERATION, &diagnostics))?;
                let entry = match answer {
                    ImageResponse::Body { bytes, content_type } => {
                        DiskImageEntry::Image(RemoteImage { bytes, content_type })
                    }
                    ImageResponse::Nothing => {
                        debug!("No image is served at {owned_url}");
                        DiskImageEntry::Nothing
                    }
                };
                let image = entry.clone().into_image();
                disk.put(&owned_url, entry).await?;
                Ok(image)
            })
            .await
            .cloned();

        let mut in_flight = self.in_flight.lock().expect("remote image in-flight mutex poisoned");
        if in_flight.get(url).is_some_and(|current| Arc::ptr_eq(current, &active)) {
            in_flight.remove(url);
        }
        result
    }

    /// Remove every file the cache holds and every row. A write that waits
    /// meanwhile keeps its answer after the clear.
    pub async fn clear(&self) -> Result<(), DbError> {
        self.disk.entries.clear().await
    }

    /// Cache `bytes` as the image at `url`, for a test that needs the cache
    /// to hold one.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn put_for_test(&self, url: &str, bytes: &[u8]) {
        let image = RemoteImage { bytes: bytes.to_vec(), content_type: ContentType::Jpeg };
        self.disk.put(url, DiskImageEntry::Image(image)).await.expect("the cache writes the image");
    }

    /// The image at `url`, which the caller needs:
    /// [`bae_catalogs::remote_image::RemoteImageFailure::NoImage`] where its
    /// host serves none.
    pub async fn fetch_required(&self, url: &str) -> Result<RemoteImage, ImageCacheError> {
        self.fetch(url).await?.ok_or_else(|| RemoteImageError::no_image(url).into())
    }
}

/// What a person's picture is fetched through, in the catalogs' words.
#[async_trait::async_trait]
impl PictureImages for RemoteImageCache {
    async fn fetch(
        &self,
        url: &str,
    ) -> Result<Option<RemoteImage>, bae_diagnostics::CategorizedError> {
        RemoteImageCache::fetch(self, url).await.map_err(|error| {
            // The library's database failed, a fault that nothing else
            // reports here.
            if let ImageCacheError::Store(database) = &error {
                self.diagnostics.report_failure("read or write the image cache", database);
            }
            bae_diagnostics::CategorizedError::new(error.category(), error)
        })
    }
}

impl DiskImageEntry {
    /// The entry a cache file holds, or why it holds none.
    fn parse(mut raw: Vec<u8>) -> Result<Self, String> {
        let header_end = raw
            .iter()
            .position(|byte| *byte == b'\n')
            .ok_or_else(|| "it has no header".to_string())?;
        let header = std::str::from_utf8(&raw[..header_end])
            .map_err(|error| format!("its header is invalid: {error}"))?;
        if header == "none" {
            return Ok(Self::Nothing);
        }
        let Some(content_type) = header.strip_prefix("image ") else {
            return Err("its entry kind is invalid".to_string());
        };
        let content_type = ContentType::from_mime(content_type);
        raw.drain(..=header_end);
        Ok(Self::Image(RemoteImage { bytes: raw, content_type }))
    }

    fn into_image(self) -> Option<RemoteImage> {
        match self {
            Self::Image(image) => Some(image),
            Self::Nothing => None,
        }
    }
}

#[cfg(test)]
#[path = "images_tests.rs"]
mod tests;
