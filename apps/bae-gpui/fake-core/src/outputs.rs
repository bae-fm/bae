use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeError, BridgeSaveFilenamePiece, BridgeSaveFolderPiece, BridgeSaveFormat,
    BridgeSavePreset, BridgeSavePresetWrite, BridgeSaveQuality,
};
use bae_gpui_bae_kit_store::PulledValues;
use bae_gpui_services::outputs::{OutputCalls, SaveChoiceRead};

use crate::FakeSettings;

/// The export queue's controls record their calls. The save formats and the save extras are the
/// library's stored settings.
pub struct FakeOutputs {
    settings: Arc<FakeSettings>,
}

impl FakeOutputs {
    pub(super) fn new(settings: Arc<FakeSettings>) -> Self {
        Self { settings }
    }

    fn command(
        &self,
        name: &'static str,
        arguments: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        let line = self.settings.line.clone();
        async move { line.write(name, &arguments, || Ok(())).await }
    }
}

impl OutputCalls for FakeOutputs {
    fn enqueue_export(
        self: Arc<Self>,
        release: String,
        directory: &Path,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        self.command("enqueue_export", format!("{release}, {:?}", path_bytes(directory)))
    }

    fn enqueue_release_save(
        self: Arc<Self>,
        release: String,
        directory: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        self.command(
            "enqueue_release_save",
            format!("{release}, {:?}, {preset}", path_bytes(directory)),
        )
    }

    async fn set_outputs_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.command("set_outputs_paused", paused.to_string()).await
    }

    async fn cancel_output(self: Arc<Self>, release: String) -> Result<(), BridgeError> {
        self.command("cancel_output", release).await
    }

    fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        self.settings.stored.subscribe_save_preset(id)
    }

    fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRead {
        self.settings.stored.subscribe_save_choice(selected)
    }

    async fn add_new_save_preset(
        self: Arc<Self>,
        zero_digit: String,
    ) -> Result<String, BridgeError> {
        self.settings.stored.add_new_save_preset(zero_digit).await
    }

    async fn rename_save_preset(
        self: Arc<Self>,
        id: String,
        name: String,
    ) -> Result<BridgeSavePresetWrite, BridgeError> {
        self.settings.stored.rename_save_preset(id, name).await
    }

    async fn change_save_preset_quality(
        self: Arc<Self>,
        id: String,
        quality: BridgeSaveQuality,
    ) -> Result<(), BridgeError> {
        self.settings.stored.change_save_preset_quality(id, quality).await
    }

    async fn change_save_preset_format(
        self: Arc<Self>,
        id: String,
        format: BridgeSaveFormat,
        zero_digit: String,
    ) -> Result<(), BridgeError> {
        self.settings.stored.change_save_preset_format(id, format, zero_digit).await
    }

    async fn delete_save_preset(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.settings.stored.delete_save_preset(id).await
    }

    async fn set_filename_pieces(
        self: Arc<Self>,
        pieces: Vec<BridgeSaveFilenamePiece>,
    ) -> Result<(), BridgeError> {
        self.settings.stored.set_filename_pieces(pieces).await
    }

    async fn set_folder_pieces(
        self: Arc<Self>,
        pieces: Vec<BridgeSaveFolderPiece>,
    ) -> Result<(), BridgeError> {
        self.settings.stored.set_folder_pieces(pieces).await
    }

    async fn set_save_embed_cover(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        self.settings.config.set_save_embed_cover(on).await
    }

    async fn set_save_cover_file(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        self.settings.config.set_save_cover_file(on).await
    }

    async fn set_save_loudness_tags(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        self.settings.config.set_save_loudness_tags(on).await
    }
}
