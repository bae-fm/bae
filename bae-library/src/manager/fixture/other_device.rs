//! Another of the person's devices that a fixture stages: a second
//! installation in this process, restored from this library's restore code
//! over in-memory storage, which writes albums whose files only it holds and
//! syncs them to this device. This device then reads those albums as a sync
//! from that device leaves them: their files are on another device.

use super::*;
#[cfg(feature = "other-device-staging")]
use coven::Storage;

/// Another of the person's devices that a [`LibraryFixture`] names: the
/// device's name and the albums whose files it alone holds, added after the
/// fixture's own albums and before the album playing.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureOtherDevice {
    pub name: String,
    pub albums: Vec<FixtureOtherDeviceAlbum>,
}

/// An album of a [`FixtureOtherDevice`]: one audio file for each track,
/// which only that device holds.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct FixtureOtherDeviceAlbum {
    pub title: String,
    /// Who the album is credited to, in credit order: at least one.
    pub artists: Vec<String>,
    pub tracks: Vec<FixtureTrackFile>,
}

/// Where a fixture's open stages another device: the in-memory storage the
/// library opens over and the other device's installation, which this
/// process runs. A debug app's UI-test host makes one for each fixture open.
#[cfg(feature = "other-device-staging")]
pub struct OtherDeviceStaging {
    storage: std::sync::Arc<coven::MemoryStorage>,
    installation: coven::Coven,
    /// The other device's app directory, a temporary folder that is removed
    /// with this staging.
    _app_dir: bae_app_dir::AppDir,
}

#[cfg(feature = "other-device-staging")]
impl OtherDeviceStaging {
    /// A staging whose storage starts empty and reads `clock`, and whose
    /// other device is another device of `installation`'s person.
    pub fn new(installation: &coven::Coven, clock: coven::ClockRef) -> std::io::Result<Self> {
        let app_dir = bae_app_dir::AppDir::temporary()?;
        let storage = coven::MemoryStorage::builder_on(clock)
            .build()
            .map_err(|error| std::io::Error::other(error.to_string()))?;
        Ok(Self {
            storage: std::sync::Arc::new(storage),
            installation: installation.another_device(app_dir.coven_app_dir()),
            _app_dir: app_dir,
        })
    }

    /// `builder` connecting to this staging's storage, for the library the
    /// fixture is written into.
    pub fn library_builder(&self, builder: coven::CovenBuilder) -> coven::CovenBuilder {
        builder.storage_connector(self.storage.clone())
    }
}

/// The S3 key the staged library's storage takes on both devices: its id
/// and its secret.
#[cfg(feature = "other-device-staging")]
const STAGING_KEY: (&str, &str) = ("staging-key", "staging-secret");

/// How many sync passes a device of the staging runs before the fixture
/// fails because what the device waits for never came. A pass over
/// in-memory storage ends at once, and the first after a write can be one
/// that began before it.
#[cfg(feature = "other-device-staging")]
const STAGING_PASSES: usize = 20;

#[cfg(feature = "other-device-staging")]
impl LibraryManager {
    /// Set this library's storage up on `staging`'s storage, restore the
    /// other device from the library's restore code, have that device write
    /// `other_device`'s albums with their files kept on it only, the album
    /// at each index added at `added` of it, and sync until this device
    /// reads each album.
    pub(super) async fn stage_other_device(
        &self,
        other_device: &FixtureOtherDevice,
        staging: &OtherDeviceStaging,
        added: impl Fn(usize) -> time::UtcDateTime,
    ) -> Result<(), LibraryFixtureError> {
        let coven::StorageConfig::S3 { bucket, region, endpoint, profile } =
            staging.storage.config()
        else {
            return Err(LibraryFixtureError::OtherDevice(
                "the in-memory storage names no S3 location".to_string(),
            ));
        };
        let (key_id, secret) = STAGING_KEY;
        self.save_s3_config(
            crate::sync::S3ConfigData {
                bucket,
                region,
                endpoint: endpoint.map(|url| url.to_string()),
                profile,
                access_key: key_id.to_string(),
                secret_key: secret.to_string(),
            },
            &|_| (),
        )
        .await?;
        let code = self.store.generate_restore_code().await.map_err(LibraryError::from)?;

        // A restore recurses deeper than the thread a fixture's open blocks
        // on allows, so it runs as a task on the library's runtime, whose
        // threads have deep stacks.
        let builder =
            bae_store::store_builder(&staging.installation, self.clock.clone(), self.ids.clone())
                .storage_connector(std::sync::Arc::new(staging.storage.for_device()));
        let name = other_device.name.clone();
        let diagnostics = self.diagnostics.clone();
        let restore = async move {
            let (_cancel, cancelled) = tokio::sync::watch::channel(false);
            crate::bootstrap::restore_from_code(
                builder,
                &code,
                Some(coven::S3Credentials {
                    access_key_id: key_id.to_string(),
                    secret_access_key: coven::SecretText::new(secret.to_string()),
                }),
                &name,
                |_| (),
                &cancelled,
                &diagnostics,
            )
            .await
        };
        let handle = self
            .diagnostics
            .spawn_ending(
                &self.runtime_handle,
                "restore a fixture's other device",
                restore,
                |ended| ended,
            )
            .outcome()
            .await
            .map_err(|unfinished| {
                LibraryFixtureError::OtherDevice(format!("its restore ended: {unfinished}"))
            })?
            .map_err(|bug| {
                LibraryFixtureError::OtherDevice(format!("its restore panicked: {bug}"))
            })?
            .map_err(|error| {
                LibraryFixtureError::OtherDevice(format!("its restore failed: {error}"))
            })?;
        let store = bae_store::Store::new(handle, self.clock.clone(), self.diagnostics.bug_sink());
        let written = self.write_other_device_albums(other_device, &store, added).await;
        let closed = store.close().await;
        let release_ids = written?;
        closed.map_err(LibraryError::from)?;

        let mut outcome = None;
        for _ in 0..STAGING_PASSES {
            if self.holds_releases(&release_ids).await? {
                return Ok(());
            }
            let answer = self.store.retry_now().await.map_err(LibraryError::from)?;
            outcome = Some(answer.await);
        }
        Err(LibraryFixtureError::OtherDevice(format!(
            "its albums never reached this device in {STAGING_PASSES} passes; the last ended \
             {outcome:?}"
        )))
    }

    /// On `store`, the other device's: write `other_device`'s albums, their
    /// files kept on that device only, and sync until storage holds every
    /// write. Returns the id of each album's release.
    async fn write_other_device_albums(
        &self,
        other_device: &FixtureOtherDevice,
        store: &bae_store::Store,
        added: impl Fn(usize) -> time::UtcDateTime,
    ) -> Result<Vec<String>, LibraryFixtureError> {
        let mut artists: Vec<DbArtist> = Vec::new();
        let mut albums = Vec::with_capacity(other_device.albums.len());
        for (index, album) in other_device.albums.iter().enumerate() {
            let (seeded, _) = self
                .seeded_track_files_album(
                    &album.title,
                    &album.artists,
                    &album.tracks,
                    coven::Place::DeviceOnly,
                    added(index),
                    &mut artists,
                )
                .await?;
            albums.push(seeded);
        }
        let release_ids = albums.iter().map(|album| album.release.id.clone()).collect();
        store.start_sync().await.map_err(LibraryError::from)?;
        bae_records::Records::new(store.clone(), self.ids.clone())
            .insert_seeded_albums(artists, albums)
            .await
            .map_err(LibraryError::from)?;
        let mut outcome = None;
        for _ in 0..STAGING_PASSES {
            if store.unsent_before_removal().await.map_err(LibraryError::from)?.writes == 0 {
                return Ok(release_ids);
            }
            let answer = store.retry_now().await.map_err(LibraryError::from)?;
            outcome = Some(answer.await);
        }
        Err(LibraryFixtureError::OtherDevice(format!(
            "its writes never reached storage in {STAGING_PASSES} passes; the last ended \
             {outcome:?}"
        )))
    }

    /// Whether this library holds every release of `release_ids`.
    async fn holds_releases(&self, release_ids: &[String]) -> Result<bool, LibraryError> {
        for release_id in release_ids {
            if self.records.find_release_by_id(release_id).await?.is_none() {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
