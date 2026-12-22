use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeAlbumHead, BridgeAlbumReleaseChoices, BridgeAlbumTrackList,
    BridgeError,
};
use bae_gpui_bae_kit_services::{AlbumPageReads, KeyedDetailDelivery, KeyedDetailQuery};
use bae_gpui_bae_kit_store::{AlbumDetail, ReleaseDetail};

use crate::{pull_queue::detail_values, OwedAnswers, PullQueue, RecordedCall};

type AlbumRead<K, V> = PullQueue<KeyedDetailDelivery<K, V>>;

pub struct FakeDetailAnswers<K, V>(Mutex<Vec<Weak<AlbumRead<K, V>>>>);

impl<K, V> Default for FakeDetailAnswers<K, V> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<K, V> FakeDetailAnswers<K, V>
where
    K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    V: Clone + Send + 'static,
{
    pub(super) fn open(
        &self,
        line: &OwedAnswers,
        name: &'static str,
        id: K,
    ) -> Result<KeyedDetailQuery<K, V>, BridgeError> {
        let source = PullQueue::new(line, name);
        let control = source.clone();
        let line = line.clone();
        let awaiting = Arc::new(Mutex::new(None));
        let target = awaiting.clone();
        let set_id = Box::new(move |id: K| {
            line.record(&RecordedCall::new(&format!("{name}.set_id"), &format!("{id:?}")))?;
            target.lock().unwrap().replace(id);
            control.expect_answer();
            Ok(())
        });
        set_id(id)?;
        self.0.lock().unwrap().push(Arc::downgrade(&source));
        Ok(KeyedDetailQuery { set_id, values: detail_values(source, awaiting) })
    }

    fn owe(&self, answer: Result<KeyedDetailDelivery<K, V>, BridgeError>) {
        self.0.lock().unwrap().retain(|read| {
            let Some(read) = read.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
    }

    pub fn answer(&self, id: K, value: Option<V>) {
        self.owe(Ok(KeyedDetailDelivery { id: Some(id), value }));
    }
}

#[derive(Default)]
pub struct FakeAlbums {
    line: OwedAnswers,
    head: FakeDetailAnswers<String, BridgeAlbumHead>,
    choices: FakeDetailAnswers<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>,
    release: FakeDetailAnswers<BridgeAlbumDetailRequest, ReleaseDetail>,
    tracks: FakeDetailAnswers<BridgeAlbumDetailRequest, BridgeAlbumTrackList>,
}

impl FakeAlbums {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, ..Self::default() }
    }

    pub fn answer_head(&self, id: String, head: Option<BridgeAlbumHead>) {
        self.head.answer(id, head);
    }

    pub fn answer_release(
        &self,
        request: BridgeAlbumDetailRequest,
        release: Option<ReleaseDetail>,
    ) {
        self.release.answer(request, release);
    }

    pub fn answer_release_failure(&self, error: BridgeError) {
        self.release.owe(Err(error));
    }

    pub fn answer_choices_and_tracks(
        &self,
        request: &BridgeAlbumDetailRequest,
        page: Option<&AlbumDetail>,
    ) {
        self.choices.answer(request.clone(), page.map(|page| page.choices.clone()));
        self.tracks.answer(request.clone(), page.map(|page| page.track_list.clone()));
    }
}

impl AlbumPageReads for FakeAlbums {
    fn subscribe_album_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeAlbumHead>, BridgeError> {
        self.head.open(&self.line, "subscribe_album_head", id)
    }

    fn subscribe_album_release_choices(
        &self,
        request: BridgeAlbumDetailRequest,
    ) -> Result<KeyedDetailQuery<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>, BridgeError>
    {
        self.choices.open(&self.line, "subscribe_album_release_choices", request)
    }

    fn subscribe_album_release(
        &self,
        request: BridgeAlbumDetailRequest,
    ) -> Result<KeyedDetailQuery<BridgeAlbumDetailRequest, ReleaseDetail>, BridgeError> {
        self.release.open(&self.line, "subscribe_album_release", request)
    }

    fn subscribe_album_track_list(
        &self,
        request: BridgeAlbumDetailRequest,
    ) -> Result<KeyedDetailQuery<BridgeAlbumDetailRequest, BridgeAlbumTrackList>, BridgeError> {
        self.tracks.open(&self.line, "subscribe_album_track_list", request)
    }
}
