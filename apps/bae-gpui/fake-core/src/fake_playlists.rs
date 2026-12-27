use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
};

use bae_gpui_bae_kit::{
    BridgeCanCreatePlaylist, BridgeError, BridgePlaylistCard, BridgePlaylistEntryRow,
    BridgePlaylistHead, BridgePlaylistListRow,
};
use bae_gpui_bae_kit_services::{KeyedDetailDelivery, KeyedDetailQuery, PlaylistReads};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    keyed_readers::KeyedReaders, pull_queue::detail_values, OwedAnswers, PullQueue, RecordedCall,
};

pub struct FakePlaylistPage {
    pub head: BridgePlaylistHead,
    pub entries: Vec<BridgePlaylistEntryRow>,
}

/// The open reads that a fixture can answer again, as core does after a write.
#[derive(Default)]
pub struct FakePlaylistReaders {
    rows: Mutex<Weak<PullQueue<Vec<BridgePlaylistListRow>>>>,
    empty: Mutex<Weak<PullQueue<bool>>>,
    heads: Arc<Mutex<DetailReaders<BridgePlaylistHead>>>,
    entries: Arc<Mutex<DetailReaders<Vec<BridgePlaylistEntryRow>>>>,
    /// What `answer_entries` last gave each playlist, which a read opened after
    /// it answers in place of the page's entries.
    answered_entries: Arc<Mutex<HashMap<String, Option<Vec<BridgePlaylistEntryRow>>>>>,
}

type DetailReaders<V> = KeyedReaders<String, KeyedDetailDelivery<String, V>>;

pub struct FakePlaylists {
    pub readers: FakePlaylistReaders,
    pub line: OwedAnswers,
    pub rows: Vec<BridgePlaylistListRow>,
    pub add_targets: Vec<BridgePlaylistCard>,
    /// What the read of `add_targets` fails with in place of answering.
    pub add_targets_failure: Option<BridgeError>,
    pub can_create: BridgeCanCreatePlaylist,
    pub pages: Arc<HashMap<String, FakePlaylistPage>>,
}

impl FakePlaylists {
    /// The same playlists and answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self {
            readers: FakePlaylistReaders::default(),
            line,
            rows: self.rows.clone(),
            add_targets: self.add_targets.clone(),
            add_targets_failure: self.add_targets_failure.clone(),
            can_create: self.can_create.clone(),
            pages: self.pages.clone(),
        })
    }
}

impl FakePlaylists {
    /// Answer the list's open read again.
    pub fn answer_rows(&self, answer: Result<Vec<BridgePlaylistListRow>, BridgeError>) {
        let read = self.readers.rows.lock().unwrap().upgrade();
        read.expect("the list is being read").owe(answer);
    }

    /// Answer the open read of whether the library has no playlist again.
    pub fn answer_empty(&self, answer: Result<bool, BridgeError>) {
        let read = self.readers.empty.lock().unwrap().upgrade();
        read.expect("the list's emptiness is being read").owe(answer);
    }

    /// Answer the open head read of the playlist `id` again, with no head once
    /// the library holds it no longer.
    pub fn answer_head(&self, id: &str, head: Option<BridgePlaylistHead>) {
        let answer = KeyedDetailDelivery { id: Some(id.to_owned()), value: head };
        self.readers.heads.lock().unwrap().owe(&id.to_owned(), answer);
    }

    /// Fail the open head read of the playlist `id`.
    pub fn fail_head(&self, id: &str, error: BridgeError) {
        self.readers.heads.lock().unwrap().fail(&id.to_owned(), error);
    }

    /// Fail the open entries read of the playlist `id`.
    pub fn fail_entries(&self, id: &str, error: BridgeError) {
        self.readers.entries.lock().unwrap().fail(&id.to_owned(), error);
    }

    /// Give the playlist `id` these entries: its open entries read answers them
    /// again, and a read opened later answers them first.
    pub fn answer_entries(&self, id: &str, entries: Option<Vec<BridgePlaylistEntryRow>>) {
        self.readers.answered_entries.lock().unwrap().insert(id.to_owned(), entries.clone());
        let answer = KeyedDetailDelivery { id: Some(id.to_owned()), value: entries };
        self.readers.entries.lock().unwrap().owe(&id.to_owned(), answer);
    }
}

impl PlaylistReads for FakePlaylists {
    fn playlist_rows(&self) -> Arc<PulledValues<Vec<BridgePlaylistListRow>>> {
        let read = PullQueue::new(&self.line, "subscribe_playlists");
        read.owe(Ok(self.rows.clone()));
        *self.readers.rows.lock().unwrap() = Arc::downgrade(&read);
        PulledValues::map(read, std::convert::identity)
    }

    fn playlist_add_targets(&self) -> Arc<PulledValues<Vec<BridgePlaylistCard>>> {
        let answer =
            self.add_targets_failure.clone().map_or_else(|| Ok(self.add_targets.clone()), Err);
        self.answering("subscribe_playlist_add_targets", answer)
    }

    fn playlists_empty(&self, own: bool) -> Arc<PulledValues<bool>> {
        if own {
            return self.read("subscribe_own_playlists_empty", self.add_targets.is_empty());
        }
        let read = PullQueue::new(&self.line, "subscribe_playlists_empty");
        read.owe(Ok(self.rows.is_empty()));
        *self.readers.empty.lock().unwrap() = Arc::downgrade(&read);
        PulledValues::map(read, std::convert::identity)
    }

    fn can_create_playlist(&self) -> Arc<PulledValues<BridgeCanCreatePlaylist>> {
        self.read("subscribe_can_create_playlist", self.can_create.clone())
    }

    fn playlist_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePlaylistHead>, BridgeError> {
        let pages = self.pages.clone();
        let readers = self.readers.heads.clone();
        self.detail("subscribe_playlist_head", id, readers, move |id| {
            pages.get(id).map(|page| page.head.clone())
        })
    }

    fn playlist_entries(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgePlaylistEntryRow>>, BridgeError> {
        let pages = self.pages.clone();
        let answered = self.readers.answered_entries.clone();
        let readers = self.readers.entries.clone();
        self.detail("subscribe_playlist_entries", id, readers, move |id| {
            let answered = answered.lock().unwrap().get(id).cloned();
            answered.unwrap_or_else(|| pages.get(id).map(|page| page.entries.clone()))
        })
    }
}

impl FakePlaylists {
    fn read<V: Send + 'static>(&self, name: &str, value: V) -> Arc<PulledValues<V>> {
        self.answering(name, Ok(value))
    }

    /// A read that owes `answer` first.
    fn answering<V: Send + 'static>(
        &self,
        name: &str,
        answer: Result<V, BridgeError>,
    ) -> Arc<PulledValues<V>> {
        let read = PullQueue::new(&self.line, name);
        read.owe(answer);
        PulledValues::map(read, std::convert::identity)
    }

    fn detail<V: Clone + Send + 'static>(
        &self,
        name: &'static str,
        id: String,
        readers: Arc<Mutex<DetailReaders<V>>>,
        lookup: impl Fn(&str) -> Option<V> + 'static,
    ) -> Result<KeyedDetailQuery<String, V>, BridgeError> {
        let read = PullQueue::new(&self.line, name);
        let change = read.clone();
        let line = self.line.clone();
        let awaiting = Arc::new(Mutex::new(None));
        let target = awaiting.clone();
        let set_id = Box::new(move |id: String| {
            line.record(&RecordedCall::new(&format!("{name}.set_id"), &id))?;
            let value = lookup(&id);
            target.lock().unwrap().replace(id.clone());
            readers.lock().unwrap().point(id.clone(), &change);
            change.expect_answer();
            change.owe(Ok(KeyedDetailDelivery { id: Some(id), value }));
            Ok(())
        });
        set_id(id)?;
        Ok(KeyedDetailQuery { set_id, values: detail_values(read, awaiting) })
    }
}
