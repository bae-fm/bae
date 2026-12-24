use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, strings::Strings, BridgeError, BridgeHost, BridgeSaveChoiceRow,
    BridgeSaveFilenamePiece, BridgeSaveFolderPiece, BridgeSaveFormat, BridgeSavePreset,
    BridgeSavePresetWrite, BridgeSettings, BridgeTransfers,
};
use bae_gpui_bae_kit_store::PulledValues;
use gpui::{Context, EventEmitter};

/// The calls [`Outputs`] makes on the export queue and the save formats.
pub trait OutputCalls: Send + Sync + 'static {
    /// Enqueue a verbatim release export to `directory`.
    fn enqueue_export(
        self: Arc<Self>,
        release: String,
        directory: &Path,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<Self>;
    /// Enqueue a release-level save to `directory` under the preset with the id `preset`.
    fn enqueue_release_save(
        self: Arc<Self>,
        release: String,
        directory: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<Self>;
    /// Pause or resume the output queue.
    fn set_outputs_paused(
        self: Arc<Self>,
        paused: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Cancel a release's export: drop a queued or failed entry, or abort the running one.
    fn cancel_output(
        self: Arc<Self>,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// A preset for a new format as core makes it, under an id of its own, its number written in
    /// the digits that start at `zero_digit`.
    fn new_save_preset(
        &self,
        existing: Vec<BridgeSavePreset>,
        zero_digit: String,
    ) -> Result<BridgeSavePreset, BridgeError>;
    /// The read of one save preset, by id, for the preset's edit sheet.
    fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>>;
    /// The read of the save formats in the order a save panel's menu lists them, with the one its
    /// pop-up shows chosen for the format `selected`.
    fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRead;
    /// Add a save preset after the others. When another preset already has the name, core answers
    /// that it is taken and saves nothing.
    fn add_save_preset(
        self: Arc<Self>,
        preset: BridgeSavePreset,
    ) -> impl Future<Output = Result<BridgeSavePresetWrite, BridgeError>> + Send + 'static;
    /// Replace the save preset with the preset's id, unless another preset already has the name.
    fn replace_save_preset(
        self: Arc<Self>,
        preset: BridgeSavePreset,
    ) -> impl Future<Output = Result<BridgeSavePresetWrite, BridgeError>> + Send + 'static;
    /// Switch the save preset with the id to the format.
    fn change_save_preset_format(
        self: Arc<Self>,
        id: String,
        format: BridgeSaveFormat,
        zero_digit: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Delete the save preset with the id.
    fn delete_save_preset(
        self: Arc<Self>,
        id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set the one file name pattern every save names its files by.
    fn set_filename_pieces(
        self: Arc<Self>,
        pieces: Vec<BridgeSaveFilenamePiece>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set the folder name pattern a release save names its folder by.
    fn set_folder_pieces(
        self: Arc<Self>,
        pieces: Vec<BridgeSaveFolderPiece>,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set whether each saved file embeds the release's cover.
    fn set_save_embed_cover(
        self: Arc<Self>,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set whether a release save writes the cover as cover.jpg in its folder.
    fn set_save_cover_file(
        self: Arc<Self>,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
    /// Set whether each saved file carries ReplayGain tags.
    fn set_save_loudness_tags(
        self: Arc<Self>,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
}

/// [`OutputCalls`] on the open library, over the calls of its transfers, its settings and its host.
pub struct AppHandleOutputs {
    transfers: Arc<BridgeTransfers>,
    settings: Arc<BridgeSettings>,
    host: Arc<BridgeHost>,
}

impl AppHandleOutputs {
    pub(crate) fn new(
        transfers: Arc<BridgeTransfers>,
        settings: Arc<BridgeSettings>,
        host: Arc<BridgeHost>,
    ) -> Self {
        Self { transfers, settings, host }
    }
}

impl OutputCalls for AppHandleOutputs {
    fn enqueue_export(
        self: Arc<Self>,
        release: String,
        directory: &Path,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        self.transfers.clone().enqueue_export(release, path_bytes(directory))
    }

    fn enqueue_release_save(
        self: Arc<Self>,
        release: String,
        directory: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        self.transfers.clone().enqueue_release_save(release, path_bytes(directory), preset)
    }

    async fn set_outputs_paused(self: Arc<Self>, paused: bool) -> Result<(), BridgeError> {
        self.transfers.clone().set_outputs_paused(paused).await
    }

    async fn cancel_output(self: Arc<Self>, release: String) -> Result<(), BridgeError> {
        self.transfers.clone().cancel_output(release).await
    }

    fn new_save_preset(
        &self,
        existing: Vec<BridgeSavePreset>,
        zero_digit: String,
    ) -> Result<BridgeSavePreset, BridgeError> {
        self.host.new_save_preset(existing, zero_digit)
    }

    fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        let source = self.settings.subscribe_save_preset(id);
        let cancel = source.clone();
        PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
    }

    fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRead {
        let source = self.settings.subscribe_save_choice(selected);
        let read = source.clone();
        let cancel = source.clone();
        SaveChoiceRead {
            values: PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()),
            select: Box::new(move |id| source.select(id)),
        }
    }

    async fn add_save_preset(
        self: Arc<Self>,
        preset: BridgeSavePreset,
    ) -> Result<BridgeSavePresetWrite, BridgeError> {
        self.settings.clone().add_save_preset(preset).await
    }

    async fn replace_save_preset(
        self: Arc<Self>,
        preset: BridgeSavePreset,
    ) -> Result<BridgeSavePresetWrite, BridgeError> {
        self.settings.clone().replace_save_preset(preset).await
    }

    async fn change_save_preset_format(
        self: Arc<Self>,
        id: String,
        format: BridgeSaveFormat,
        zero_digit: String,
    ) -> Result<(), BridgeError> {
        self.settings.clone().change_save_preset_format(id, format, zero_digit).await
    }

    async fn delete_save_preset(self: Arc<Self>, id: String) -> Result<(), BridgeError> {
        self.settings.clone().delete_save_preset(id).await
    }

    async fn set_filename_pieces(
        self: Arc<Self>,
        pieces: Vec<BridgeSaveFilenamePiece>,
    ) -> Result<(), BridgeError> {
        self.settings.clone().set_filename_pieces(pieces).await
    }

    async fn set_folder_pieces(
        self: Arc<Self>,
        pieces: Vec<BridgeSaveFolderPiece>,
    ) -> Result<(), BridgeError> {
        self.settings.clone().set_folder_pieces(pieces).await
    }

    async fn set_save_embed_cover(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_save_embed_cover(on).await
    }

    async fn set_save_cover_file(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_save_cover_file(on).await
    }

    async fn set_save_loudness_tags(self: Arc<Self>, on: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_save_loudness_tags(on).await
    }
}

/// A save panel's read of the format its pop-up shows: the values core answers, and the call that
/// moves the selection the answer is for.
pub struct SaveChoiceRead {
    pub values: Arc<PulledValues<Vec<BridgeSaveChoiceRow>>>,
    pub select: Box<dyn Fn(String) -> Result<(), BridgeError>>,
}

/// The id of a format the person added, emitted once core has saved it. An event, not state: each
/// open save panel chooses the format when it hears it.
pub struct AddedSavePreset(pub String);

/// The export queue's controls and the save formats' reads and writes. The queue itself lives in
/// core.
pub struct Outputs<C: OutputCalls> {
    calls: Arc<C>,
}

impl<C: OutputCalls> EventEmitter<AddedSavePreset> for Outputs<C> {}

impl<C: OutputCalls> Outputs<C> {
    pub fn new(calls: Arc<C>) -> Self {
        Self { calls }
    }

    /// The calls that these reads and writes make, for a command that runs apart from them.
    pub fn calls(&self) -> Arc<C> {
        self.calls.clone()
    }

    pub fn enqueue_export(
        &self,
        release: String,
        directory: &Path,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().enqueue_export(release, directory)
    }

    pub fn enqueue_release_save(
        &self,
        release: String,
        directory: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().enqueue_release_save(release, directory, preset)
    }

    pub fn set_outputs_paused(
        &self,
        paused: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().set_outputs_paused(paused)
    }

    pub fn cancel_output(
        &self,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().cancel_output(release)
    }

    pub fn new_save_preset(
        &self,
        existing: Vec<BridgeSavePreset>,
        strings: &Strings,
    ) -> Result<BridgeSavePreset, BridgeError> {
        self.calls.new_save_preset(existing, strings.zero_digit())
    }

    pub fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        self.calls.subscribe_save_preset(id)
    }

    pub fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRead {
        self.calls.subscribe_save_choice(selected)
    }

    /// Add `preset` after the other formats. When core saves it, this emits
    /// [`AddedSavePreset`].
    pub fn add_save_preset(
        &self,
        preset: BridgeSavePreset,
        cx: &Context<Self>,
    ) -> impl Future<Output = Result<BridgeSavePresetWrite, BridgeError>> + 'static + use<C> {
        let calls = self.calls.clone();
        let (owner, mut app) = (cx.weak_entity(), cx.to_async());
        async move {
            let id = preset.id.clone();
            let outcome = calls.add_save_preset(preset).await?;
            if matches!(outcome, BridgeSavePresetWrite::Saved) {
                // A library that has closed has no panel to hear of the format.
                drop(owner.update(&mut app, |_, cx| cx.emit(AddedSavePreset(id))));
            }
            Ok(outcome)
        }
    }

    pub fn replace_save_preset(
        &self,
        preset: BridgeSavePreset,
    ) -> impl Future<Output = Result<BridgeSavePresetWrite, BridgeError>> + 'static + use<C> {
        self.calls.clone().replace_save_preset(preset)
    }

    pub fn change_save_preset_format(
        &self,
        id: String,
        format: BridgeSaveFormat,
        strings: &Strings,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().change_save_preset_format(id, format, strings.zero_digit())
    }

    pub fn delete_save_preset(
        &self,
        id: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().delete_save_preset(id)
    }

    pub fn set_filename_pieces(
        &self,
        pieces: Vec<BridgeSaveFilenamePiece>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().set_filename_pieces(pieces)
    }

    pub fn set_folder_pieces(
        &self,
        pieces: Vec<BridgeSaveFolderPiece>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().set_folder_pieces(pieces)
    }

    pub fn set_save_embed_cover(
        &self,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().set_save_embed_cover(on)
    }

    pub fn set_save_cover_file(
        &self,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().set_save_cover_file(on)
    }

    pub fn set_save_loudness_tags(
        &self,
        on: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().set_save_loudness_tags(on)
    }
}
