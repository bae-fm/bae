use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeConfig, BridgeError, BridgeRecordedStorage, BridgeSaving};
use bae_gpui_bae_kit_store::{SubscriptionEnd, UnansweredCount};
use gpui::{App, Entity};

use crate::{settings_read::FollowedSettings, LibrarySessionSeed, LibrarySettings, SettingsRead};

pub struct ConfigStore {
    config: FollowedSettings<BridgeConfig>,
    saving: FollowedSettings<BridgeSaving>,
    recorded_storage: FollowedSettings<BridgeRecordedStorage>,
}

impl ConfigStore {
    pub(crate) fn new(
        settings: &impl LibrarySettings,
        config: BridgeConfig,
        seed: &LibrarySessionSeed,
        unanswered: &UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut App,
    ) -> Self {
        let on_error: Rc<dyn Fn(BridgeError)> = Rc::new(on_error);
        let config = FollowedSettings::start(
            Some(config),
            settings.subscribe_config(),
            unanswered,
            on_error.clone(),
            cx,
        );
        let saving = FollowedSettings::start(
            Some(seed.saving.clone()),
            settings.subscribe_saving(),
            unanswered,
            on_error.clone(),
            cx,
        );
        let recorded_storage = FollowedSettings::start(
            Some(seed.recorded_storage.clone()),
            settings.subscribe_recorded_storage(),
            unanswered,
            on_error,
            cx,
        );
        Self { config, saving, recorded_storage }
    }

    pub fn config(&self) -> &Entity<SettingsRead<BridgeConfig>> {
        self.config.value()
    }

    pub fn saving(&self) -> &Entity<SettingsRead<BridgeSaving>> {
        self.saving.value()
    }

    pub fn recorded_storage(&self) -> &Entity<SettingsRead<BridgeRecordedStorage>> {
        self.recorded_storage.value()
    }

    pub fn stop(&mut self) -> [SubscriptionEnd; 3] {
        [self.config.stop(), self.saving.stop(), self.recorded_storage.stop()]
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ConfigEdit {
    AlbumHeadDetail(bae_gpui_bae_kit::BridgeAlbumHeadDetail),
    LibraryFullWidth(bool),
    IdentifyAutomatically(bool),
    ImportWhenIdentified(bool),
    ImportDestination(bae_gpui_bae_kit::BridgeImportDestination),
    MetadataSourceEnabled { source: bae_gpui_bae_kit::BridgeLookupCatalog, enabled: bool },
}
