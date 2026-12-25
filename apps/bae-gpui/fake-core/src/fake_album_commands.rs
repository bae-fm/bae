use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::{path_bytes, BridgeError, BridgeRatingTarget, BridgeStars};
use bae_gpui_bae_kit_services::AlbumWrites;
use bae_gpui_services::track_save::TrackSave;

use crate::OwedAnswers;

pub struct FakeAlbumCommands {
    pub line: OwedAnswers,
    pub write: Option<Result<(), BridgeError>>,
    /// Whether the album of a deleted release goes with it.
    pub release_takes_album: bool,
    pub suggested_name: Option<Result<String, BridgeError>>,
}

impl FakeAlbumCommands {
    /// The same answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        let (write, suggested_name) = (self.write.clone(), self.suggested_name.clone());
        let release_takes_album = self.release_takes_album;
        Arc::new(Self { line, write, release_takes_album, suggested_name })
    }

    fn write(
        &self,
        operation: &'static str,
        arguments: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        let line = self.line.clone();
        let result = self.write.clone();
        async move { line.write_answer(operation, &arguments, &result).await }
    }
}

impl AlbumWrites for FakeAlbumCommands {
    fn set_rating(
        &self,
        target: BridgeRatingTarget,
        stars: Option<BridgeStars>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("set_rating", format!("{target:?}, {stars:?}"))
    }

    fn set_hearted(
        &self,
        target: BridgeRatingTarget,
        hearted: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("set_hearted", format!("{target:?}, {hearted}"))
    }

    fn delete_album(&self, id: String) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("delete_album", id)
    }

    fn delete_release(
        &self,
        id: String,
    ) -> impl Future<Output = Result<bool, BridgeError>> + 'static {
        let line = self.line.clone();
        let takes_album = self.release_takes_album;
        let result = self.write.clone().map(|written| written.map(|()| takes_album));
        async move { line.write_answer("delete_release", &id, &result).await }
    }

    fn set_primary_release(
        &self,
        album: String,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("set_primary_release", format!("{album}, {release}"))
    }
}

impl TrackSave for FakeAlbumCommands {
    fn save_track(
        self: Arc<Self>,
        track: String,
        destination: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + Send + 'static + use<> {
        self.write("save_track", format!("{track}, {:?}, {preset}", path_bytes(destination)))
    }

    async fn suggested_name(self: Arc<Self>, track: String) -> Result<String, BridgeError> {
        self.line.answer("save_track_suggested_name", &track, &self.suggested_name).await
    }
}
