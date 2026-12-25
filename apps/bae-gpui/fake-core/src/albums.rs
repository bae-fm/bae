use std::sync::{Arc, Mutex, Weak};

use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeAlbumHead, BridgeAlbumReleaseChoices, BridgeAlbumTrackList,
    BridgeError, BridgeReleaseDetails, BridgeTrackCredits,
};
use bae_gpui_bae_kit_services::{
    AlbumDetailsReads, AlbumPageReads, KeyedDetailDelivery, KeyedDetailQuery,
};
use bae_gpui_bae_kit_store::{AlbumDetail, ReleaseDetail};

use crate::{pull_queue::detail_values, FakeAnswers, OwedAnswers, PullQueue, RecordedCall};

type AlbumRead<K, V> = PullQueue<KeyedDetailDelivery<K, V>>;
/// A keyed read, and the queue of its answers.
type ReadAndQueue<K, V> = (KeyedDetailQuery<K, V>, Arc<AlbumRead<K, V>>);

pub struct FakeDetailAnswers<K, V> {
    reads: Mutex<Vec<Weak<AlbumRead<K, V>>>>,
    /// The error with which the next open is refused.
    refusal: Mutex<Option<BridgeError>>,
}

impl<K, V> Default for FakeDetailAnswers<K, V> {
    fn default() -> Self {
        Self { reads: Mutex::default(), refusal: Mutex::default() }
    }
}

impl<K, V> FakeDetailAnswers<K, V>
where
    K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    V: Clone + Send + 'static,
{
    pub fn open(
        &self,
        line: &OwedAnswers,
        name: &'static str,
        id: K,
    ) -> Result<KeyedDetailQuery<K, V>, BridgeError> {
        self.open_answered(line, name, id, |_| None)
    }

    /// [`Self::open`], answering at once each id that `known` has a value for.
    fn open_answered(
        &self,
        line: &OwedAnswers,
        name: &'static str,
        id: K,
        known: impl Fn(&K) -> Option<V> + 'static,
    ) -> Result<KeyedDetailQuery<K, V>, BridgeError> {
        self.open_known(line, name, id, move |id| known(id).map(Some))
    }

    /// [`Self::open`], answering at once each id that `known` answers, with a value or with
    /// none.
    pub fn open_known(
        &self,
        line: &OwedAnswers,
        name: &'static str,
        id: K,
        known: impl Fn(&K) -> Option<Option<V>> + 'static,
    ) -> Result<KeyedDetailQuery<K, V>, BridgeError> {
        let (query, source) = answered_detail(line, name, id, move |id| Ok(known(id).map(Ok)))?;
        if let Some(error) = self.refusal.lock().unwrap().take() {
            return Err(error);
        }
        self.reads.lock().unwrap().push(Arc::downgrade(&source));
        Ok(query)
    }

    /// Refuse the next open with `error` at once, after its calls are recorded.
    pub fn refuse_next_open(&self, error: BridgeError) {
        self.refusal.lock().unwrap().replace(error);
    }

    fn owe(&self, answer: Result<KeyedDetailDelivery<K, V>, BridgeError>) {
        self.reads.lock().unwrap().retain(|read| {
            let Some(read) = read.upgrade() else { return false };
            read.owe(answer.clone());
            true
        });
    }

    pub fn answer(&self, id: K, value: Option<V>) {
        self.owe(Ok(KeyedDetailDelivery { id: Some(id), value }));
    }

    /// Fail each open read with `error`.
    pub fn fail(&self, error: BridgeError) {
        self.owe(Err(error));
    }
}

#[derive(Default)]
pub struct FakeAlbums {
    line: OwedAnswers,
    pub details: Arc<FakeAnswers<String, Option<BridgeReleaseDetails>>>,
    pub credits: Arc<FakeAnswers<String, Option<BridgeTrackCredits>>>,
    /// The page that answers the album page's reads of its album as each opens or is
    /// pointed elsewhere. A request that names no release gets it too. A test without a
    /// page answers each read itself.
    pub page: Option<Arc<AlbumDetail>>,
    head: FakeDetailAnswers<String, BridgeAlbumHead>,
    choices: FakeDetailAnswers<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>,
    release: FakeDetailAnswers<BridgeAlbumDetailRequest, ReleaseDetail>,
    tracks: FakeDetailAnswers<BridgeAlbumDetailRequest, BridgeAlbumTrackList>,
}

impl FakeAlbums {
    pub fn new(line: OwedAnswers) -> Self {
        Self { line, ..Self::default() }
    }

    /// The same page, Details and Credits answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self {
            line,
            details: self.details.clone(),
            credits: self.credits.clone(),
            page: self.page.clone(),
            ..Self::default()
        })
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
        let page = self.page.clone();
        self.head.open_answered(&self.line, "subscribe_album_head", id, move |id| {
            page.as_deref().filter(|page| page.head.album.id == *id).map(|page| page.head.clone())
        })
    }

    fn subscribe_album_release_choices(
        &self,
        request: BridgeAlbumDetailRequest,
    ) -> Result<KeyedDetailQuery<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>, BridgeError>
    {
        let page = self.page.clone();
        self.choices.open_answered(
            &self.line,
            "subscribe_album_release_choices",
            request,
            move |request| answering(page.as_deref(), request).map(|page| page.choices.clone()),
        )
    }

    fn subscribe_album_release(
        &self,
        request: BridgeAlbumDetailRequest,
    ) -> Result<KeyedDetailQuery<BridgeAlbumDetailRequest, ReleaseDetail>, BridgeError> {
        let page = self.page.clone();
        self.release.open_answered(&self.line, "subscribe_album_release", request, move |request| {
            answering(page.as_deref(), request).map(|page| page.release.clone())
        })
    }

    fn subscribe_album_track_list(
        &self,
        request: BridgeAlbumDetailRequest,
    ) -> Result<KeyedDetailQuery<BridgeAlbumDetailRequest, BridgeAlbumTrackList>, BridgeError> {
        let page = self.page.clone();
        self.tracks.open_answered(
            &self.line,
            "subscribe_album_track_list",
            request,
            move |request| answering(page.as_deref(), request).map(|page| page.track_list.clone()),
        )
    }
}

/// `page`, when it answers `request`.
fn answering<'a>(
    page: Option<&'a AlbumDetail>,
    request: &BridgeAlbumDetailRequest,
) -> Option<&'a AlbumDetail> {
    page.filter(|page| {
        let chosen = request.chosen_release_id.as_ref();
        page.head.album.id == request.album_id
            && chosen.is_none_or(|release| *release == page.release.id)
    })
}

impl AlbumDetailsReads for FakeAlbums {
    fn release_details(
        &self,
        release: String,
    ) -> Result<KeyedDetailQuery<String, BridgeReleaseDetails>, BridgeError> {
        keyed_detail(&self.line, "subscribe_release_details", release, self.details.clone())
    }

    fn track_credits(
        &self,
        track: String,
    ) -> Result<KeyedDetailQuery<String, BridgeTrackCredits>, BridgeError> {
        keyed_detail(&self.line, "subscribe_track_credits", track, self.credits.clone())
    }
}

/// A keyed read that owes the fixture's answers for each id it is pointed at.
pub(super) fn keyed_detail<K, V>(
    line: &OwedAnswers,
    name: &'static str,
    id: K,
    fixtures: Arc<FakeAnswers<K, Option<V>>>,
) -> Result<KeyedDetailQuery<K, V>, BridgeError>
where
    K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    V: Clone + Send + 'static,
{
    let (query, _) = answered_detail(line, name, id, move |id| fixtures.get(name, id))?;
    Ok(query)
}

/// A keyed read, with its queue, that owes what `answers` gives for each id it is pointed
/// at.
fn answered_detail<K, V, A>(
    line: &OwedAnswers,
    name: &'static str,
    id: K,
    answers: impl Fn(&K) -> Result<A, BridgeError> + 'static,
) -> Result<ReadAndQueue<K, V>, BridgeError>
where
    K: Clone + PartialEq + std::fmt::Debug + Send + 'static,
    V: Clone + Send + 'static,
    A: IntoIterator<Item = Result<Option<V>, BridgeError>>,
{
    let source = PullQueue::new(line, name);
    let target = source.clone();
    let line = line.clone();
    let awaiting = Arc::new(Mutex::new(None));
    let current = awaiting.clone();
    let set_id = Box::new(move |id: K| {
        line.record(&RecordedCall::new(&format!("{name}.set_id"), &format!("{id:?}")))?;
        let answers = answers(&id)?;
        current.lock().unwrap().replace(id.clone());
        target.expect_answer();
        for answer in answers {
            target.owe(answer.map(|value| KeyedDetailDelivery { id: Some(id.clone()), value }));
        }
        Ok(())
    });
    set_id(id)?;
    let values = detail_values(source.clone(), awaiting);
    Ok((KeyedDetailQuery { set_id, values }, source))
}
