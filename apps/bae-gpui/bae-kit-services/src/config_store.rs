use bae_gpui_bae_kit::{
    BridgeConfig, BridgeMemberAccess, BridgeRecordedStorage, BridgeSaveExtras,
    BridgeSaveFilenamePattern, BridgeSaveFolderPattern, BridgeSavePreset, BridgeSaving,
    BridgeStorageLocation, LibraryHome,
};
use gpui::{App, AppContext, Entity};

use crate::playback_store::write;

/// Mirrors core's live reads of preferences, saving and recorded storage. Each value of the saving
/// read, and the preferences read's extras of saved files, notifies when that value changes.
#[derive(Clone)]
pub struct ConfigStore {
    config: Entity<BridgeConfig>,
    save_extras: Entity<BridgeSaveExtras>,
    save_presets: Entity<Vec<BridgeSavePreset>>,
    can_delete_save_preset: Entity<bool>,
    last_save_preset: Entity<BridgeSavePreset>,
    filename_pattern: Entity<BridgeSaveFilenamePattern>,
    folder_pattern: Entity<BridgeSaveFolderPattern>,
    recorded: Entity<BridgeRecordedStorage>,
    home: Entity<LibraryHome>,
}

impl ConfigStore {
    pub fn new(
        config: BridgeConfig,
        saving: BridgeSaving,
        recorded: BridgeRecordedStorage,
        cx: &mut App,
    ) -> Self {
        Self {
            save_extras: cx.new(|_| config.save_extras.clone()),
            config: cx.new(|_| config),
            save_presets: cx.new(|_| saving.save_presets),
            can_delete_save_preset: cx.new(|_| saving.can_delete_save_preset),
            last_save_preset: cx.new(|_| saving.last_save_preset),
            filename_pattern: cx.new(|_| saving.filename_pattern),
            folder_pattern: cx.new(|_| saving.folder_pattern),
            home: cx.new(|_| LibraryHome::of(recorded.location.as_ref())),
            recorded: cx.new(|_| recorded),
        }
    }

    pub fn config(&self) -> &Entity<BridgeConfig> {
        &self.config
    }

    pub fn save_extras(&self) -> &Entity<BridgeSaveExtras> {
        &self.save_extras
    }

    pub fn save_presets(&self) -> &Entity<Vec<BridgeSavePreset>> {
        &self.save_presets
    }

    pub fn can_delete_save_preset(&self) -> &Entity<bool> {
        &self.can_delete_save_preset
    }

    pub fn last_save_preset(&self) -> &Entity<BridgeSavePreset> {
        &self.last_save_preset
    }

    pub fn filename_pattern(&self) -> &Entity<BridgeSaveFilenamePattern> {
        &self.filename_pattern
    }

    pub fn folder_pattern(&self) -> &Entity<BridgeSaveFolderPattern> {
        &self.folder_pattern
    }

    pub fn recorded(&self) -> &Entity<BridgeRecordedStorage> {
        &self.recorded
    }

    /// Where the library is stored, as core's recorded storage says.
    pub fn storage<'a>(&self, cx: &'a App) -> Option<&'a BridgeStorageLocation> {
        self.recorded.read(cx).location.as_ref()
    }

    /// This person's access as the library records it.
    pub fn storage_access(&self, cx: &App) -> Option<BridgeMemberAccess> {
        self.recorded.read(cx).access.clone()
    }

    /// Where the library is kept.
    pub fn home(&self) -> &Entity<LibraryHome> {
        &self.home
    }

    /// Whether the person chooses where each import goes. The computer that keeps the library has
    /// each release where the person imported it from.
    pub fn chooses_import_destination(&self, cx: &App) -> bool {
        self.syncs(cx) && *self.home.read(cx) != LibraryHome::ThisComputer
    }

    pub fn syncs(&self, cx: &App) -> bool {
        self.storage(cx).is_some()
    }

    pub fn apply_config_snapshot(&self, config: BridgeConfig, cx: &mut App) {
        write(&self.save_extras, config.save_extras.clone(), cx);
        write(&self.config, config, cx);
    }

    pub fn apply_saving_snapshot(&self, saving: BridgeSaving, cx: &mut App) {
        write(&self.save_presets, saving.save_presets, cx);
        write(&self.can_delete_save_preset, saving.can_delete_save_preset, cx);
        write(&self.last_save_preset, saving.last_save_preset, cx);
        write(&self.filename_pattern, saving.filename_pattern, cx);
        write(&self.folder_pattern, saving.folder_pattern, cx);
    }

    pub fn apply_recorded_storage_snapshot(&self, recorded: BridgeRecordedStorage, cx: &mut App) {
        write(&self.home, LibraryHome::of(recorded.location.as_ref()), cx);
        write(&self.recorded, recorded, cx);
    }
}
