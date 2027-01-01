use std::sync::{Arc, Mutex, OnceLock};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{LibrarySessionSeed, LibrarySettings};
use bae_gpui_bae_kit_store::PulledValues;

use crate::session_read::SessionRead;
use crate::{FakeLibrary, OwedAnswers};

pub struct FakeSettings {
    pub(super) line: OwedAnswers,
    pub(super) library: Arc<FakeLibrary>,
    recorded_storage: Arc<Mutex<SessionRead<BridgeRecordedStorage>>>,
    pub config: crate::FakeConfigSettings,
    pub stored: crate::FakeStoredSettings,
    pub members: Arc<crate::FakeMemberSettings>,
    pub library_name: crate::FakeLibraryName,
    pub device_storage: crate::FakeDeviceStorage,
    pub ratings: Arc<crate::FakeRatingSystems>,
    pub pairing: Arc<crate::FakeAddDevice>,
    pub restore: Arc<crate::FakeRestoreCode>,
    pub(super) sync: OnceLock<Arc<crate::FakeSync>>,
}

impl FakeSettings {
    pub(super) fn new(line: OwedAnswers, library: Arc<FakeLibrary>) -> Self {
        let storage =
            library.seed.as_ref().map(|seed| seed.recorded_storage.clone()).map_err(Clone::clone);
        let saving = library.seed.as_ref().map(|seed| seed.saving.clone()).map_err(Clone::clone);
        library.members.lock().unwrap().seed_membership(library.membership.clone());
        let library_name = crate::FakeLibraryName::new(line.clone(), &library);
        let device_storage = crate::FakeDeviceStorage::new(line.clone(), &library);
        let ratings =
            Arc::new(crate::FakeRatingSystems::new(line.clone(), library.ratings.clone(), Ok(())));
        let pairing = Arc::new(crate::FakeAddDevice::new(line.clone(), library.pairing.clone()));
        let restore = Arc::new(crate::FakeRestoreCode::new(
            line.clone(),
            Ok(library.restore_code.lock().unwrap().clone()),
        ));
        let stored = crate::FakeStoredSettings::new(line.clone(), saving);
        if let Some(script) = library.script_saving {
            script(&stored);
        }
        let mut member_reads = crate::FakeMemberReads::default();
        member_reads
            .admin_changes
            .set(BridgeAdminChangePlace::Library, vec![Ok(library.admin_changes.clone())]);
        Self {
            config: crate::FakeConfigSettings::new(
                line.clone(),
                library.config.clone(),
                library.config_edit.clone(),
                library.config_refusals.clone(),
                library.servers.clone(),
                library.discogs.clone(),
            ),
            stored,
            members: Arc::new(crate::FakeMemberSettings::for_library(
                line.clone(),
                member_reads,
                pairing.clone(),
                library.members.clone(),
            )),
            library_name,
            device_storage,
            ratings,
            pairing,
            restore,
            line,
            library,
            recorded_storage: Arc::new(Mutex::new(SessionRead::new(storage))),
            sync: OnceLock::new(),
        }
    }

    /// Records that the library is stored as `storage` says, as core does when that changes.
    pub fn publish_recorded_storage(&self, storage: BridgeRecordedStorage) {
        self.recorded_storage.lock().unwrap().publish(storage);
    }

    /// The library's sync, made on the first call, so a library nobody asks for its sync opens
    /// none of the sync's reads.
    pub fn sync(&self) -> Arc<crate::FakeSync> {
        self.sync
            .get_or_init(|| {
                Arc::new(crate::FakeSync::for_library(
                    &self.line,
                    self.recorded_storage.clone(),
                    self.seed().map(|seed| seed.uploads_paused),
                    self.library.sync_shown.clone(),
                    std::mem::take(&mut *self.library.sync_replies.lock().unwrap()),
                    self.library.kept.clone(),
                ))
            })
            .clone()
    }

    pub(super) fn seed(&self) -> Result<&LibrarySessionSeed, BridgeError> {
        self.library.seed.as_ref().map_err(Clone::clone)
    }
}

impl LibrarySettings for FakeSettings {
    async fn get_saving(self: Arc<Self>) -> Result<BridgeSaving, BridgeError> {
        self.stored.get_saving().await
    }

    async fn get_recorded_storage(self: Arc<Self>) -> Result<BridgeRecordedStorage, BridgeError> {
        self.line
            .call("get_recorded_storage", "", || self.recorded_storage.lock().unwrap().get())
            .await
    }

    async fn get_config(self: Arc<Self>) -> Result<BridgeConfig, BridgeError> {
        self.config.get_config().await
    }

    async fn set_sort_language(self: Arc<Self>, tag: String) -> Result<(), BridgeError> {
        self.config.set_sort_language(tag).await
    }

    fn subscribe_config(&self) -> Arc<PulledValues<BridgeConfig>> {
        self.config.subscribe_config()
    }

    fn subscribe_saving(&self) -> Arc<PulledValues<BridgeSaving>> {
        self.stored.subscribe_saving()
    }

    fn subscribe_recorded_storage(&self) -> Arc<PulledValues<BridgeRecordedStorage>> {
        self.recorded_storage.lock().unwrap().subscribe(&self.line, "subscribe_recorded_storage")
    }
    fn subscribe_subsonic(&self) -> Arc<PulledValues<BridgeSubsonicView>> {
        self.config.subscribe_subsonic()
    }
    async fn get_discogs_token(self: Arc<Self>) -> Result<Option<String>, BridgeError> {
        self.config.get_discogs_token().await
    }
    async fn save_discogs_token(
        self: Arc<Self>,
        token: String,
    ) -> Result<BridgeDiscogsSaveOutcome, BridgeError> {
        self.config.save_discogs_token(token).await
    }
    async fn revalidate_discogs_token(self: Arc<Self>) -> Result<(), BridgeError> {
        self.config.revalidate_discogs_token().await
    }
}
