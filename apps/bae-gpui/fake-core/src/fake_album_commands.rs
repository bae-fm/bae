use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::{path_bytes, BridgeError, BridgeRatingTarget, BridgeStars};
use bae_gpui_bae_kit_services::{AlbumWrites, TrackSave};

use crate::OwedAnswers;

pub struct FakeAlbumCommands {
    pub line: OwedAnswers,
    pub write: Option<Result<(), BridgeError>>,
    pub name: Option<Result<String, BridgeError>>,
}

impl FakeAlbumCommands {
    /// The same answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self { line, write: self.write.clone(), name: self.name.clone() })
    }

    fn write(
        &self,
        operation: &'static str,
        arguments: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let result = self.write.clone();
        async move { line.answer(operation, &arguments, &result).await }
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

    fn set_primary_release(
        &self,
        album: String,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("set_primary_release", format!("{album}, {release}"))
    }
}

impl TrackSave for FakeAlbumCommands {
    fn save_track_suggested_name(
        &self,
        track: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let name = self.name.clone();
        async move { line.answer("save_track_suggested_name", &track, &name).await }
    }

    fn save_track(
        &self,
        track: String,
        destination: &Path,
        preset: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        self.write("save_track", format!("{track}, {:?}, {preset}", path_bytes(destination)))
    }
}
