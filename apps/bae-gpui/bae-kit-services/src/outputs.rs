use std::{future::Future, path::Path, sync::Arc};

use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{
    path_bytes, strings::Strings, BridgeError, BridgeHost, BridgeSaveChoiceRow,
    BridgeSaveFilenamePiece, BridgeSaveFolderPiece, BridgeSaveFormat, BridgeSavePreset,
    BridgeSavePresetWrite, BridgeSettings, BridgeTransfersFastValue,
    BridgeTransfersFastValueChange,
};
use bae_gpui_bae_kit_store::{
    follow_transfer, FastStream, LatestFeed, LatestStream, PulledValues, ValueFollowing,
};
use gpui::{App, Context, EventEmitter, Task};

pub struct OutputStore {
    percents: LatestStream<u8>,
    _feed: LatestFeed<u8>,
}

impl OutputStore {
    pub fn new(
        source: Arc<impl FastStream<Change = BridgeTransfersFastValueChange>>,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &App,
    ) -> Self {
        let (percents, feed) = follow_transfer(
            source,
            |value| match value {
                BridgeTransfersFastValue::ExportPercent { percent } => percent,
                other => panic!("An export percent feed delivered {other:?}"),
            },
            on_error,
            cx,
        );
        Self { percents, _feed: feed }
    }

    pub fn follow_release(
        &self,
        release: &str,
        receive: impl Fn(Option<&u8>, &mut App) + 'static,
    ) -> (Option<u8>, ValueFollowing<u8>) {
        self.percents.follow(release.as_bytes().to_vec(), receive)
    }
}

pub struct SaveChoiceRead {
    pub values: Arc<PulledValues<Vec<BridgeSaveChoiceRow>>>,
    pub select: Box<dyn Fn(String) -> Result<(), BridgeError>>,
}

pub struct AddedSavePreset(pub String);

pub struct Outputs {
    transfers: Arc<BridgeTransfers>,
    settings: Arc<BridgeSettings>,
    host: Arc<BridgeHost>,
}

impl EventEmitter<AddedSavePreset> for Outputs {}

impl Outputs {
    pub(crate) fn bridge(
        transfers: Arc<BridgeTransfers>,
        settings: Arc<BridgeSettings>,
        host: Arc<BridgeHost>,
    ) -> Self {
        Self { transfers, settings, host }
    }

    pub async fn enqueue_export(
        &self,
        release: String,
        directory: &Path,
    ) -> Result<(), BridgeError> {
        self.transfers.clone().enqueue_export(release, path_bytes(directory)).await
    }

    pub async fn enqueue_release_save(
        &self,
        release: String,
        directory: &Path,
        preset: String,
    ) -> Result<(), BridgeError> {
        self.transfers.clone().enqueue_release_save(release, path_bytes(directory), preset).await
    }

    pub async fn set_outputs_paused(&self, paused: bool) -> Result<(), BridgeError> {
        self.transfers.clone().set_outputs_paused(paused).await
    }

    pub async fn cancel_output(&self, release: String) -> Result<(), BridgeError> {
        self.transfers.clone().cancel_output(release).await
    }

    pub fn new_save_preset(
        &self,
        existing: Vec<BridgeSavePreset>,
        strings: &Strings,
    ) -> Result<BridgeSavePreset, BridgeError> {
        self.host.new_save_preset(existing, strings.zero_digit())
    }

    pub fn subscribe_save_choice(&self, selected: String) -> SaveChoiceRead {
        let source = self.settings.subscribe_save_choice(selected);
        let read = source.clone();
        let cancel = source.clone();
        SaveChoiceRead {
            values: PulledValues::new(move || read.clone().next(), move || cancel.clone().cancel()),
            select: Box::new(move |id| source.select(id)),
        }
    }

    pub fn subscribe_save_preset(&self, id: String) -> Arc<PulledValues<Option<BridgeSavePreset>>> {
        let source = self.settings.subscribe_save_preset(id);
        let cancel = source.clone();
        PulledValues::new(move || source.clone().next(), move || cancel.clone().cancel())
    }

    pub fn add_save_preset(
        &self,
        preset: BridgeSavePreset,
        cx: &Context<Self>,
    ) -> Task<Result<BridgeSavePresetWrite, BridgeError>> {
        let settings = self.settings.clone();
        cx.spawn(async move |owner, cx| {
            let id = preset.id.clone();
            let outcome = settings.add_save_preset(preset).await?;
            if matches!(outcome, BridgeSavePresetWrite::Saved) {
                drop(owner.update(cx, |_, cx| cx.emit(AddedSavePreset(id))));
            }
            Ok(outcome)
        })
    }

    pub async fn replace_save_preset(
        &self,
        preset: BridgeSavePreset,
    ) -> Result<BridgeSavePresetWrite, BridgeError> {
        self.settings.clone().replace_save_preset(preset).await
    }

    pub async fn delete_save_preset(&self, id: String) -> Result<(), BridgeError> {
        self.settings.clone().delete_save_preset(id).await
    }

    pub async fn change_save_preset_format(
        &self,
        id: String,
        format: BridgeSaveFormat,
        strings: &Strings,
    ) -> Result<(), BridgeError> {
        self.settings.clone().change_save_preset_format(id, format, strings.zero_digit()).await
    }

    pub async fn set_filename_pieces(
        &self,
        pieces: Vec<BridgeSaveFilenamePiece>,
    ) -> Result<(), BridgeError> {
        self.settings.clone().set_filename_pieces(pieces).await
    }

    pub async fn set_folder_pieces(
        &self,
        pieces: Vec<BridgeSaveFolderPiece>,
    ) -> Result<(), BridgeError> {
        self.settings.clone().set_folder_pieces(pieces).await
    }

    pub async fn set_save_embed_cover(&self, on: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_save_embed_cover(on).await
    }

    pub async fn set_save_cover_file(&self, on: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_save_cover_file(on).await
    }

    pub async fn set_save_loudness_tags(&self, on: bool) -> Result<(), BridgeError> {
        self.settings.clone().set_save_loudness_tags(on).await
    }
}

/// The two operations used by the track's Save as sheet.
pub trait TrackSave {
    fn save_track_suggested_name(
        &self,
        track: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + 'static + use<Self>;

    fn save_track(
        &self,
        track: String,
        destination: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<Self>;
}

impl TrackSave for Outputs {
    fn save_track_suggested_name(
        &self,
        track: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + 'static + use<> {
        self.transfers.clone().save_track_suggested_name(track)
    }

    fn save_track(
        &self,
        track: String,
        destination: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.transfers.clone().save_track(track, path_bytes(destination), preset)
    }
}
