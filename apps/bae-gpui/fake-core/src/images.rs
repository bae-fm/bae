use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeError, BridgeGallerySource, BridgeImageRef, BridgePictureTiles,
    BridgePictureTurnSignal, BridgeRemoteImageSet, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, PictureTileKey};

use crate::{OwedAnswers, RecordedCall};

type Bytes = Result<Option<Vec<u8>>, BridgeError>;
type Levels = Result<BridgePictureTiles, BridgeError>;

#[derive(Default)]
struct Answers {
    bytes: BTreeMap<RecordedCall, Bytes>,
    levels: BTreeMap<RecordedCall, Levels>,
    turns: BTreeMap<RecordedCall, Arc<BridgePictureTurnSignal>>,
}

#[derive(Clone, Default)]
pub struct FakeImages {
    line: OwedAnswers,
    answers: Arc<Mutex<Answers>>,
}

impl FakeImages {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, answers: Arc::default() }
    }

    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self { line, answers: self.answers.clone() })
    }

    pub fn answer_image(&self, content: &ImageContent, pixels: u32, answer: Bytes) {
        self.answers.lock().unwrap().bytes.insert(image_call(content, pixels), answer);
    }

    pub fn answer_picture(
        &self,
        source: BridgeCoverImageSource,
        pixels: u32,
        answer: Result<Vec<u8>, BridgeError>,
    ) {
        self.answer_image(&source.into(), pixels, answer.map(Some));
    }

    pub fn answer_levels(&self, source: &BridgeCoverImageSource, answer: Levels) {
        self.answers.lock().unwrap().levels.insert(levels_call(source), answer);
    }

    pub fn answer_tile(
        &self,
        source: &BridgeCoverImageSource,
        key: PictureTileKey,
        answer: Result<Vec<u8>, BridgeError>,
    ) {
        self.answers.lock().unwrap().bytes.insert(tile_call(source, key), answer.map(Some));
    }

    pub fn picture_turn(&self, source: &BridgeCoverImageSource, pixels: u32) -> ImageTurn {
        let request = image_call(&source.clone().into(), pixels);
        self.answers.lock().unwrap().turns[&request].turn().into()
    }

    async fn bytes(&self, call: RecordedCall) -> Bytes {
        self.line
            .image(&call.name, &call.arguments, || {
                let answer = self.answers.lock().unwrap().bytes.get(&call).cloned();
                answer.unwrap_or_else(|| self.line.unexpected(call.clone()))
            })
            .await
    }

    async fn picture_bytes(&self, call: RecordedCall) -> Result<Vec<u8>, BridgeError> {
        self.bytes(call).await.map(|bytes| bytes.expect("this image call returns bytes"))
    }
}

fn image_call(content: &ImageContent, pixels: u32) -> RecordedCall {
    use BridgeCoverImageSource::*;
    match content {
        ImageContent::Avatar { member, .. } => RecordedCall::new("avatar", member),
        ImageContent::Picture(Library { image }) => {
            RecordedCall::new("fetch_library_image_bytes", &format!("{image:?}, {pixels}"))
        }
        ImageContent::Picture(ReleaseImage { release_id, source }) => RecordedCall::new(
            "fetch_release_image_bytes",
            &format!("{release_id}, {source:?}, {pixels}"),
        ),
        ImageContent::Picture(Remote { image }) => {
            RecordedCall::new("fetch_remote_image_bytes", &format!("{image:?}, {pixels}"))
        }
        ImageContent::Picture(source @ (Local { .. } | Embedded { .. })) => {
            RecordedCall::new("picture", &format!("{source:?}, {pixels}"))
        }
    }
}

fn levels_call(source: &BridgeCoverImageSource) -> RecordedCall {
    RecordedCall::new("picture_tiles", &format!("{source:?}"))
}

fn tile_call(source: &BridgeCoverImageSource, key: PictureTileKey) -> RecordedCall {
    RecordedCall::new("picture_tile", &format!("{source:?}, {key:?}"))
}

impl ImageCore for FakeImages {
    async fn fetch_library_image_bytes(
        self: &Arc<Self>,
        image: BridgeImageRef,
        pixels: u32,
    ) -> Bytes {
        self.bytes(image_call(&BridgeCoverImageSource::Library { image }.into(), pixels)).await
    }

    async fn fetch_release_image_bytes(
        self: &Arc<Self>,
        release_id: String,
        source: BridgeGallerySource,
        pixels: u32,
    ) -> Result<Vec<u8>, BridgeError> {
        self.picture_bytes(image_call(
            &BridgeCoverImageSource::ReleaseImage { release_id, source }.into(),
            pixels,
        ))
        .await
    }

    async fn fetch_remote_image_bytes(
        self: &Arc<Self>,
        image: BridgeRemoteImageSet,
        pixels: u32,
    ) -> Bytes {
        self.bytes(image_call(&BridgeCoverImageSource::Remote { image }.into(), pixels)).await
    }

    async fn picture(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        pixels: u32,
        turn: Arc<BridgePictureTurnSignal>,
    ) -> Result<Vec<u8>, BridgeError> {
        let call = image_call(&source.into(), pixels);
        self.answers.lock().unwrap().turns.insert(call.clone(), turn);
        self.picture_bytes(call).await
    }

    async fn fetch_avatar_bytes(self: &Arc<Self>, member: String) -> Bytes {
        self.bytes(RecordedCall::new("avatar", &member)).await
    }

    async fn picture_tiles(self: &Arc<Self>, source: BridgeCoverImageSource) -> Levels {
        let call = levels_call(&source);
        self.line
            .image(&call.name, &call.arguments, || {
                let answer = self.answers.lock().unwrap().levels.get(&call).cloned();
                answer.unwrap_or_else(|| self.line.unexpected(call.clone()))
            })
            .await
    }

    async fn picture_tile(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        level: u32,
        x: u32,
        y: u32,
    ) -> Result<Vec<u8>, BridgeError> {
        self.picture_bytes(tile_call(&source, PictureTileKey { level, x, y })).await
    }
}
