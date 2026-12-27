//! The library a cast test casts from: the parts casting uses, each built
//! over one test store, with playback on a device that plays nothing.

use std::sync::Arc;

use bae_diagnostics::Diagnostics;
use bae_members::{Membership, Profiles};
use bae_playback::audio_output::FailingAudioDevice;
use bae_playback::renderer::CastPicker;
use bae_playback::tables::{PlaybackNowRow, PlaybackQueueTables, PlaybackTimelineRow};
use bae_playback::{PlaybackHandle, PlaybackService, WallPlaybackClock};
use bae_preferences::PreferencesRow;
use bae_records::Records;
use bae_store::Store;
use bae_track_audio::TrackStreams;
use bae_util::test_files::TestFolder;
use tokio::runtime::Handle;
use tokio_util::sync::CancellationToken;

use crate::airplay::owner_wait::ReplyTimer;
use crate::renderer::RendererDiscovery;
use crate::session_server::ServingNetwork;
use crate::CastController;

/// An open library as casting sees it. Dropping it stops its playback.
pub(crate) struct CastLibrary {
    playback: PlaybackHandle,
    cast_picker: CastPicker,
    store: Store,
    membership: Membership,
    records: Records,
    files: coven::FileBudget,
    track_streams: TrackStreams,
    preferences: PreferencesRow,
    profiles: Profiles,
}

impl Drop for CastLibrary {
    fn drop(&mut self) {
        self.playback.stop_and_join();
    }
}

/// A release [`CastLibrary::import_release`] imported.
pub(crate) struct ImportedRelease {
    pub release_id: String,
    pub track_ids: Vec<String>,
    /// The folder the release's files are in, which must outlive playback.
    pub album_dir: TestFolder,
}

impl CastLibrary {
    /// A library over a new test store in the folder beside it, which must
    /// outlive it.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub(crate) async fn open() -> (Self, TestFolder) {
        let folder = TestFolder::new();
        let store =
            Store::new_test(bae_import::TEST_SCHEMA, folder.path(), Arc::new(coven::SystemClock))
                .await;
        let ids = store.test_sources().ids().clone();
        let files = store.test_sources().files().clone();
        let clock = store.test_sources().clock().clone();
        let diagnostics = Diagnostics::noop();
        let records = Records::new(store.clone(), ids.clone());
        let profiles = Profiles::new(store.clone(), files.clone());
        let replay_gain_mode = bae_preferences::preferences(&store).await.unwrap().replay_gain_mode;
        let playback = PlaybackService::start_with_audio_device(
            store.clone(),
            records.clone(),
            profiles.clone(),
            ids,
            files.clone(),
            PlaybackQueueTables::new(store.clone()),
            PlaybackNowRow::new(store.clone()).await.unwrap(),
            PlaybackTimelineRow::new(store.clone()).await.unwrap(),
            diagnostics.clone(),
            Handle::current(),
            50,
            false,
            Box::new(FailingAudioDevice),
            Arc::new(WallPlaybackClock::new(clock)),
            replay_gain_mode,
        );
        let track_streams =
            TrackStreams::new(Arc::new(records.clone()), files.clone(), diagnostics);
        let library = Self {
            playback,
            cast_picker: CastPicker::new(store.clone()),
            membership: Membership::new(store.clone()),
            records,
            files,
            track_streams,
            preferences: PreferencesRow::new(store.clone()),
            profiles,
            store,
        };
        (library, folder)
    }

    /// A controller casting from the library, as the composition root starts
    /// one, with its session server on `serving`.
    pub(crate) fn controller(
        &self,
        runtime: Handle,
        discovery: RendererDiscovery,
        serving: ServingNetwork,
        ids: coven::IdSourceRef,
        device_secrets: coven::Coven,
        reply_timer: Arc<dyn ReplyTimer>,
    ) -> Arc<CastController> {
        CastController::start_serving_on(
            self.playback.clone(),
            self.cast_picker.clone(),
            self.store.clone(),
            self.membership.clone(),
            self.records.clone(),
            self.files.clone(),
            self.track_streams.clone(),
            runtime,
            discovery,
            serving,
            ids,
            device_secrets,
            Diagnostics::noop(),
            reply_timer,
        )
    }

    pub(crate) fn preferences(&self) -> &PreferencesRow {
        &self.preferences
    }

    pub(crate) fn store(&self) -> &Store {
        &self.store
    }

    pub(crate) fn playback(&self) -> &PlaybackHandle {
        &self.playback
    }

    pub(crate) fn membership(&self) -> &Membership {
        &self.membership
    }

    pub(crate) fn records(&self) -> &Records {
        &self.records
    }

    pub(crate) fn files(&self) -> &coven::FileBudget {
        &self.files
    }

    pub(crate) fn track_streams(&self) -> &TrackStreams {
        &self.track_streams
    }

    /// Import `release` from a folder holding the files `write_files` writes.
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    pub(crate) async fn import_release(
        &self,
        release: bae_catalogs::discogs::DiscogsRelease,
        write_files: impl FnOnce(&TestFolder),
    ) -> ImportedRelease {
        let store = self.store.clone();
        let diagnostics = Diagnostics::noop();
        let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
        let catalogs = bae_import::CatalogSessions::new(
            fakes.providers(),
            store.clone(),
            self.preferences.clone(),
            diagnostics.clone(),
            Handle::current(),
        );
        catalogs
            .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
            .await
            .expect("the test Discogs key is stored");
        let release_key = fakes.seed_discogs_test_release(release);
        let album_dir = TestFolder::new();
        write_files(&album_dir);
        let closing = CancellationToken::new();
        let import = bae_import::ImportService::start(
            Handle::current(),
            store.clone(),
            self.records.clone(),
            bae_records::ReleaseCoverLists::new(store.clone()),
            catalogs,
            bae_local_cache::images::RemoteImageCache::for_test(
                bae_util::http::Http::for_test(),
                store.clone(),
                diagnostics.clone(),
            ),
            self.profiles.clone(),
            diagnostics,
            bae_import::tables::ImportTables::new(store.clone()),
            bae_import::import_list::ImportList::new(store.clone()),
            store.test_sources().clock().clone(),
            store.test_sources().ids().clone(),
            self.files.clone(),
            std::num::NonZeroUsize::MIN,
            closing.child_token(),
        )
        .await
        .expect("the test import service starts");
        let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
        import
            .send_command(bae_import::ImportCommand {
                candidate_key: bae_import::CandidateKey::from(b"cast".to_vec()),
                ..bae_import::test_imports::folder_import(
                    &import_id,
                    album_dir.path().to_path_buf(),
                    bae_import::test_imports::discogs_release(release_key),
                )
            })
            .await
            .expect("the import service accepts the folder");
        let mut progress = import.subscribe_import(import_id);
        let (release_id, _album_id) =
            bae_import::test_imports::wait_for_import_complete(&mut progress).await;
        let track_ids = self
            .records
            .get_tracks_for_release(&release_id)
            .await
            .expect("the imported release's tracks are read")
            .into_iter()
            .map(|track| track.id)
            .collect();
        ImportedRelease { release_id, track_ids, album_dir }
    }
}

/// A multi-threaded runtime with every driver enabled, for a `#[test]` that
/// drives a runtime-driven service.
pub(crate) fn multi_thread_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("multi-threaded test runtime")
}

/// [`multi_thread_runtime`] with a [`CastLibrary`] open on it.
pub(crate) fn runtime_with_cast_library() -> (tokio::runtime::Runtime, CastLibrary, TestFolder) {
    let runtime = multi_thread_runtime();
    let (library, folder) = runtime.block_on(CastLibrary::open());
    (runtime, library, folder)
}
