use std::{future::Future, path::Path, sync::Arc};

use bae_gpui_bae_kit::{
    path_bytes, BridgeAlbumHeadDetail, BridgeError, BridgeRatingTarget, BridgeReleaseDetails,
    BridgeReleaseGallery, BridgeReleaseGalleryRequest, BridgeStars, BridgeTrackCredits,
};
use bae_gpui_bae_kit_services::{
    AlbumDetailsReads, AlbumDisplayWrites, AlbumWrites, KeyedDetailDelivery, KeyedDetailQuery,
    TrackSave,
};

use crate::{FakeAnswers, OwedAnswers, PullQueue, RecordedCall};

pub struct FakeAlbumCommands {
    pub line: OwedAnswers,
    pub write: Result<(), BridgeError>,
    pub name: Result<String, BridgeError>,
}

impl FakeAlbumCommands {
    fn write(
        &self,
        operation: &'static str,
        arguments: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let result = self.write.clone();
        async move { line.call(operation, &arguments, || result).await }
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

impl AlbumDisplayWrites for FakeAlbumCommands {
    fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("set_library_full_width", enabled.to_string())
    }

    fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.write("set_album_head_detail", format!("{detail:?}"))
    }
}

impl TrackSave for FakeAlbumCommands {
    fn save_track_suggested_name(
        &self,
        track: String,
    ) -> impl Future<Output = Result<String, BridgeError>> + 'static + use<> {
        let line = self.line.clone();
        let name = self.name.clone();
        async move { line.call("save_track_suggested_name", &track, || name).await }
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

pub struct FakeAlbumDetails {
    pub line: OwedAnswers,
    pub details: Arc<FakeAnswers<String, Option<BridgeReleaseDetails>>>,
    pub credits: Arc<FakeAnswers<String, Option<BridgeTrackCredits>>>,
    pub galleries: Arc<FakeAnswers<BridgeReleaseGalleryRequest, Option<BridgeReleaseGallery>>>,
}

impl AlbumDetailsReads for FakeAlbumDetails {
    fn release_details(
        &self,
        release: String,
    ) -> Result<KeyedDetailQuery<String, BridgeReleaseDetails>, BridgeError> {
        detail(&self.line, "subscribe_release_details", release, self.details.clone())
    }

    fn track_credits(
        &self,
        track: String,
    ) -> Result<KeyedDetailQuery<String, BridgeTrackCredits>, BridgeError> {
        detail(&self.line, "subscribe_track_credits", track, self.credits.clone())
    }

    fn release_gallery(
        &self,
        request: BridgeReleaseGalleryRequest,
    ) -> Result<KeyedDetailQuery<BridgeReleaseGalleryRequest, BridgeReleaseGallery>, BridgeError>
    {
        detail(&self.line, "subscribe_release_gallery", request, self.galleries.clone())
    }
}

fn detail<K, V>(
    line: &OwedAnswers,
    name: &'static str,
    id: K,
    fixtures: Arc<FakeAnswers<K, Option<V>>>,
) -> Result<KeyedDetailQuery<K, V>, BridgeError>
where
    K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    V: Clone + Send + 'static,
{
    let source = PullQueue::new(line, name);
    let target = source.clone();
    let line = line.clone();
    let awaiting = Arc::new(std::sync::Mutex::new(None));
    let current = awaiting.clone();
    let set_id = Box::new(move |id: K| {
        line.record(&RecordedCall::new(&format!("{name}.set_id"), &format!("{id:?}")))?;
        let answers = fixtures.get(name, &id)?;
        current.lock().unwrap().replace(id.clone());
        target.expect_answer();
        for answer in answers {
            target.owe(answer.map(|value| KeyedDetailDelivery { id: Some(id.clone()), value }));
        }
        Ok(())
    });
    set_id(id)?;
    Ok(KeyedDetailQuery { set_id, values: crate::pull_queue::detail_values(source, awaiting) })
}
