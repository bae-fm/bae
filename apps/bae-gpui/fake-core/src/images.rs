use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeError, BridgeGallerySource, BridgeImageRef, BridgePictureFit,
    BridgePictureSlot, BridgePictureTiles, BridgePictureTurn, BridgePictureTurnSignal,
    BridgeRemoteImageSet, ShareChange,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, PictureTileKey};

use crate::{FakeStream, OwedAnswers, RecordedCall};

type Bytes = Result<Option<Vec<u8>>, BridgeError>;
type Levels = Result<BridgePictureTiles, BridgeError>;

#[derive(Default)]
struct Answers {
    bytes: BTreeMap<RecordedCall, Bytes>,
    /// What a picture answers at a size that `bytes` has no answer for, by its source.
    at_every_size: BTreeMap<String, Bytes>,
    /// The catalogs' pictures that never arrive.
    never_arriving: BTreeSet<String>,
    /// The single reads that never answer, of pictures that other reads are answered for.
    never_answered: BTreeSet<RecordedCall>,
    levels: BTreeMap<RecordedCall, Levels>,
    turns: BTreeMap<RecordedCall, Arc<BridgePictureTurnSignal>>,
    /// The stream of the newest picture read the app follows.
    read_shares: Weak<FakeStream<ShareChange>>,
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

    /// The stream of the newest picture read the app follows, which a test owes the read's
    /// share.
    pub fn read_shares(&self) -> Arc<FakeStream<ShareChange>> {
        let newest = self.answers.lock().unwrap().read_shares.upgrade();
        newest.expect("the app follows a picture read")
    }

    pub fn answer_image(
        &self,
        content: &ImageContent,
        pixels: u32,
        fit: BridgePictureFit,
        answer: Bytes,
    ) {
        let call = image_call(content, BridgePictureSlot { pixels, fit });
        self.answers.lock().unwrap().bytes.insert(call, answer);
    }

    /// Answers the picture `source` with `answer` at each size a view asks for and
    /// [`Self::answer_picture`] gave no answer for, for a screen whose layout sets its
    /// pictures' sizes.
    pub fn answer_picture_at_every_size(&self, source: &BridgeCoverImageSource, answer: Bytes) {
        self.answers.lock().unwrap().at_every_size.insert(format!("{source:?}"), answer);
    }

    /// Never answers the reads of the catalog's picture `image`, which the app then shows as
    /// still arriving.
    pub fn never_answer_remote_picture(&self, image: &BridgeRemoteImageSet) {
        self.answers.lock().unwrap().never_arriving.insert(format!("{image:?}"));
    }

    /// Never answers the read of the picture `source` whole, `pixels` across, which the app then
    /// shows as still arriving. A read of the picture at another size is answered.
    pub fn never_answer_whole_picture(&self, source: BridgeCoverImageSource, pixels: u32) {
        let slot = BridgePictureSlot { pixels, fit: BridgePictureFit::Contain };
        let call = image_call(&source.into(), slot);
        self.answers.lock().unwrap().never_answered.insert(call);
    }

    pub fn answer_picture(
        &self,
        source: BridgeCoverImageSource,
        pixels: u32,
        fit: BridgePictureFit,
        answer: Result<Vec<u8>, BridgeError>,
    ) {
        self.answer_image(&source.into(), pixels, fit, answer.map(Some));
    }

    /// Serves `bytes` at `url` as the cover a catalog has of an album the library lacks.
    pub fn answer_catalog_cover(&self, url: &str, bytes: Vec<u8>) {
        self.answers.lock().unwrap().bytes.insert(catalog_cover_call(url), Ok(Some(bytes)));
    }

    /// Serves `bytes` at `url` as the picture a source has of a person.
    pub fn answer_source_picture(&self, url: &str, bytes: Vec<u8>) {
        self.answers.lock().unwrap().bytes.insert(source_picture_call(url), Ok(Some(bytes)));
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

    pub fn picture_turn(
        &self,
        source: &BridgeCoverImageSource,
        pixels: u32,
        fit: BridgePictureFit,
    ) -> BridgePictureTurn {
        let request = image_call(&source.clone().into(), BridgePictureSlot { pixels, fit });
        self.answers.lock().unwrap().turns[&request].turn()
    }

    async fn bytes(&self, call: RecordedCall) -> Bytes {
        self.line
            .image(&call.name, &call.arguments, || {
                let answer = self.answers.lock().unwrap().bytes.get(&call).cloned();
                answer.unwrap_or_else(|| self.line.unexpected(call.clone()))
            })
            .await
    }

    /// The picture `source` at `slot`'s size.
    async fn sized(&self, source: BridgeCoverImageSource, slot: BridgePictureSlot) -> Bytes {
        let every_size =
            self.answers.lock().unwrap().at_every_size.get(&format!("{source:?}")).cloned();
        let call = image_call(&source.into(), slot);
        if self.answers.lock().unwrap().never_answered.contains(&call) {
            return self.line.unanswered_image(&call.name, &call.arguments).await;
        }
        self.line
            .image(&call.name, &call.arguments, || {
                let answer = self.answers.lock().unwrap().bytes.get(&call).cloned();
                answer.or(every_size).unwrap_or_else(|| self.line.unexpected(call.clone()))
            })
            .await
    }
}

/// The bytes of a read that has no answer without them.
fn returned(bytes: Bytes) -> Result<Vec<u8>, BridgeError> {
    bytes.map(|bytes| bytes.expect("this image call returns bytes"))
}

fn image_call(content: &ImageContent, slot: BridgePictureSlot) -> RecordedCall {
    use BridgeCoverImageSource::*;
    match content {
        ImageContent::Avatar { member, .. } => RecordedCall::new("avatar", member),
        ImageContent::CatalogCover { url } => catalog_cover_call(url),
        ImageContent::SourcePicture { url } => source_picture_call(url),
        ImageContent::Picture(Library { image }) => {
            RecordedCall::new("fetch_library_image_bytes", &format!("{image:?}, {slot:?}"))
        }
        ImageContent::Picture(ReleaseImage { release_id, source }) => RecordedCall::new(
            "fetch_release_image_bytes",
            &format!("{release_id}, {source:?}, {slot:?}"),
        ),
        ImageContent::Picture(Remote { image }) => {
            RecordedCall::new("fetch_remote_image_bytes", &format!("{image:?}, {slot:?}"))
        }
        ImageContent::Picture(source @ (Local { .. } | Embedded { .. })) => {
            RecordedCall::new("picture", &format!("{source:?}, {slot:?}"))
        }
    }
}

/// The read of a catalog's cover, which the catalog serves at one size.
fn catalog_cover_call(url: &str) -> RecordedCall {
    RecordedCall::new("fetch_catalog_cover_bytes", url)
}

/// The read of a source's picture of a person, which the source serves at one size.
fn source_picture_call(url: &str) -> RecordedCall {
    RecordedCall::new("fetch_source_picture_bytes", url)
}

fn levels_call(source: &BridgeCoverImageSource) -> RecordedCall {
    RecordedCall::new("picture_tiles", &format!("{source:?}"))
}

fn tile_call(source: &BridgeCoverImageSource, key: PictureTileKey) -> RecordedCall {
    RecordedCall::new("picture_tile", &format!("{source:?}, {key:?}"))
}

impl ImageCore for FakeImages {
    type ReadShares = FakeStream<ShareChange>;

    fn feed_picture_read_share(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
    ) -> Arc<FakeStream<ShareChange>> {
        let arguments = format!("{source:?}, {slot:?}");
        self.line.record_infallible_with("feed_picture_read_share", &arguments);
        let stream = FakeStream::new(&self.line, "picture_read_share");
        self.answers.lock().unwrap().read_shares = Arc::downgrade(&stream);
        stream
    }

    async fn fetch_library_image_bytes(
        self: &Arc<Self>,
        image: BridgeImageRef,
        slot: BridgePictureSlot,
    ) -> Bytes {
        self.sized(BridgeCoverImageSource::Library { image }, slot).await
    }

    async fn fetch_release_image_bytes(
        self: &Arc<Self>,
        release_id: String,
        source: BridgeGallerySource,
        slot: BridgePictureSlot,
    ) -> Result<Vec<u8>, BridgeError> {
        let source = BridgeCoverImageSource::ReleaseImage { release_id, source };
        returned(self.sized(source, slot).await)
    }

    async fn fetch_remote_image_bytes(
        self: &Arc<Self>,
        image: BridgeRemoteImageSet,
        slot: BridgePictureSlot,
    ) -> Bytes {
        let never = self.answers.lock().unwrap().never_arriving.contains(&format!("{image:?}"));
        let source = BridgeCoverImageSource::Remote { image };
        if never {
            let call = image_call(&source.into(), slot);
            return self.line.unanswered_image(&call.name, &call.arguments).await;
        }
        self.sized(source, slot).await
    }

    async fn picture(
        self: &Arc<Self>,
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
        turn: Arc<BridgePictureTurnSignal>,
    ) -> Result<Vec<u8>, BridgeError> {
        let call = image_call(&source.clone().into(), slot);
        self.answers.lock().unwrap().turns.insert(call, turn);
        returned(self.sized(source, slot).await)
    }

    async fn fetch_avatar_bytes(self: &Arc<Self>, member: String) -> Bytes {
        self.bytes(RecordedCall::new("avatar", &member)).await
    }

    async fn fetch_catalog_cover_bytes(self: &Arc<Self>, url: String) -> Bytes {
        self.bytes(catalog_cover_call(&url)).await
    }

    async fn fetch_source_picture_bytes(
        self: &Arc<Self>,
        url: String,
    ) -> Result<Vec<u8>, BridgeError> {
        returned(self.bytes(source_picture_call(&url)).await)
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
        returned(self.bytes(tile_call(&source, PictureTileKey { level, x, y })).await)
    }
}
