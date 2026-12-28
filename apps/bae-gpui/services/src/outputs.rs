use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    diagnostics::BugReports, path_bytes, strings::Strings, BridgeError, BridgeSaveChoiceRow,
    BridgeSaveFilenamePiece, BridgeSaveFolderPiece, BridgeSaveFormat, BridgeSavePreset,
    BridgeSavePresetWrite, BridgeSaveQuality, BridgeSettings, BridgeTransfers,
};
use bae_gpui_bae_kit_store::{pulled, PulledValues};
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
    /// The read of one save preset, by id, for the preset's edit sheet.
    fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>>;
    /// Core's read of the save formats in the order a save panel's menu lists them, with the one
    /// its pop-up shows marked chosen for the format `selected`.
    fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRows;
    /// Add a new format after the others, as core makes it, and answer its id. Core names it
    /// from the stored formats in the same write, the number in the digits that start at
    /// `zero_digit`.
    fn add_new_save_preset(
        self: Arc<Self>,
        zero_digit: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + Send + 'static;
    /// Rename the save preset with the id, unless another preset already has the name.
    fn rename_save_preset(
        self: Arc<Self>,
        id: String,
        name: String,
    ) -> impl Future<Output = Result<BridgeSavePresetWrite, BridgeError>> + Send + 'static;
    /// Set the bit depth or the bitrate of the save preset with the id.
    fn change_save_preset_quality(
        self: Arc<Self>,
        id: String,
        quality: BridgeSaveQuality,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static;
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

/// [`OutputCalls`] on the open library, over the calls of its transfers and its settings.
pub struct AppHandleOutputs {
    transfers: Arc<BridgeTransfers>,
    settings: Arc<BridgeSettings>,
}

impl AppHandleOutputs {
    pub(crate) fn new(transfers: Arc<BridgeTransfers>, settings: Arc<BridgeSettings>) -> Self {
        Self { transfers, settings }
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

    fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        pulled!(self.settings.subscribe_save_preset(id))
    }

    fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRows {
        let source = self.settings.subscribe_save_choice(selected);
        SaveChoiceRows {
            rows: pulled!(source.clone()),
            select: Box::new(move |id| source.select(id)),
        }
    }

    async fn add_new_save_preset(
        self: Arc<Self>,
        zero_digit: String,
    ) -> Result<String, BridgeError> {
        self.settings.clone().add_new_save_preset(zero_digit).await
    }

    async fn rename_save_preset(
        self: Arc<Self>,
        id: String,
        name: String,
    ) -> Result<BridgeSavePresetWrite, BridgeError> {
        self.settings.clone().rename_save_preset(id, name).await
    }

    async fn change_save_preset_quality(
        self: Arc<Self>,
        id: String,
        quality: BridgeSaveQuality,
    ) -> Result<(), BridgeError> {
        self.settings.clone().change_save_preset_quality(id, quality).await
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

/// Moves the selection that the answers of a read of the save formats are for.
type SelectFormat = Box<dyn Fn(String) -> Result<(), BridgeError>>;

/// Core's answers of a save panel's read of the formats, and the call that moves their selection.
pub struct SaveChoiceRows {
    pub rows: Arc<PulledValues<Vec<BridgeSaveChoiceRow>>>,
    pub select: SelectFormat,
}

/// The formats a save panel's pop-up lists, in menu order, and which of them it shows chosen.
pub struct SaveChoices {
    pub presets: Vec<BridgeSavePreset>,
    /// The index in `presets` of the chosen format.
    pub chosen: usize,
}

/// A save panel's read of the format its pop-up shows: the values, and the call that moves the
/// selection the values are for.
pub struct SaveChoiceRead {
    pub values: Arc<PulledValues<SaveChoices>>,
    pub select: SelectFormat,
}

impl SaveChoiceRead {
    /// The read of `rows`, core's answers. An answer that marks no format chosen is a bug, which
    /// goes to `reporter`, and the read fails with it.
    fn new(SaveChoiceRows { rows, select }: SaveChoiceRows, reporter: BugReports) -> Self {
        let values = PulledValues::try_map(rows, move |rows: Vec<BridgeSaveChoiceRow>| {
            let Some(chosen) = rows.iter().position(|row| row.chosen) else {
                let detail = "the read marked no format chosen";
                reporter.report("Read the save formats", detail);
                return Err(BridgeError::internal(detail));
            };
            Ok(SaveChoices { presets: rows.into_iter().map(|row| row.preset).collect(), chosen })
        });
        Self { values, select }
    }
}

/// The id of a format the person added, emitted once core has saved it. An event, not state: each
/// open save panel chooses the format when it hears it.
pub struct AddedSavePreset(pub String);

/// The export queue's controls and the save formats' reads and writes. The queue itself lives in
/// core.
pub struct Outputs<C: OutputCalls> {
    calls: Arc<C>,
    reporter: BugReports,
}

impl<C: OutputCalls> EventEmitter<AddedSavePreset> for Outputs<C> {}

impl<C: OutputCalls> Outputs<C> {
    /// `reporter` hears of an answer of a read that lacks what core always gives.
    pub fn new(calls: Arc<C>, reporter: BugReports) -> Self {
        Self { calls, reporter }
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

    pub fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        self.calls.subscribe_save_preset(id)
    }

    /// The read of the save formats in the order a save panel's menu lists them, with the one its
    /// pop-up shows chosen for the format `selected`.
    pub fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRead {
        SaveChoiceRead::new(self.calls.subscribe_save_choice(selected), self.reporter.clone())
    }

    /// Add a new format after the others and answer its id. When core saves it, this emits
    /// [`AddedSavePreset`].
    pub fn add_new_save_preset(
        &self,
        strings: &Strings,
        cx: &Context<Self>,
    ) -> impl Future<Output = Result<String, BridgeError>> + 'static + use<C> {
        let calls = self.calls.clone();
        let zero_digit = strings.zero_digit();
        let (owner, mut app) = (cx.weak_entity(), cx.to_async());
        async move {
            let id = calls.add_new_save_preset(zero_digit).await?;
            // A library that has closed has no panel to hear of the format.
            owner.update_unless_released(&mut app, |_, cx| cx.emit(AddedSavePreset(id.clone())));
            Ok(id)
        }
    }

    pub fn rename_save_preset(
        &self,
        id: String,
        name: String,
    ) -> impl Future<Output = Result<BridgeSavePresetWrite, BridgeError>> + 'static + use<C> {
        self.calls.clone().rename_save_preset(id, name)
    }

    pub fn change_save_preset_quality(
        &self,
        id: String,
        quality: BridgeSaveQuality,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<C> {
        self.calls.clone().change_save_preset_quality(id, quality)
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
