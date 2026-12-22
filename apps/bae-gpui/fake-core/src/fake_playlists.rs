use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    BridgeCanCreatePlaylist, BridgeError, BridgePlaylistCard, BridgePlaylistEntryRow,
    BridgePlaylistHead, BridgePlaylistListRow,
};
use bae_gpui_bae_kit_services::{
    KeyedDetailDelivery, KeyedDetailQuery, PlaylistCommands, PlaylistCreate, PlaylistEdit,
    PlaylistReads,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{pull_queue::detail_values, OwedAnswers, PullQueue, RecordedCall};

pub struct FakePlaylistPage {
    pub head: BridgePlaylistHead,
    pub entries: Vec<BridgePlaylistEntryRow>,
}

pub struct FakePlaylists {
    pub line: OwedAnswers,
    pub rows: Vec<BridgePlaylistListRow>,
    pub add_targets: Vec<BridgePlaylistCard>,
    pub can_create: BridgeCanCreatePlaylist,
    pub pages: Arc<HashMap<String, FakePlaylistPage>>,
    pub create: Result<String, BridgeError>,
    pub edit: Result<(), BridgeError>,
}

impl PlaylistReads for FakePlaylists {
    fn playlist_rows(&self) -> Arc<PulledValues<Vec<BridgePlaylistListRow>>> {
        self.read("subscribe_playlists", self.rows.clone())
    }

    fn playlist_add_targets(&self) -> Arc<PulledValues<Vec<BridgePlaylistCard>>> {
        self.read("subscribe_playlist_add_targets", self.add_targets.clone())
    }

    fn playlist_count(&self, own: bool) -> Arc<PulledValues<u64>> {
        let (name, count) = if own {
            ("subscribe_own_playlist_count", self.add_targets.len())
        } else {
            ("subscribe_playlist_count", self.rows.len())
        };
        self.read(name, count as u64)
    }

    fn can_create_playlist(&self) -> Arc<PulledValues<BridgeCanCreatePlaylist>> {
        self.read("subscribe_can_create_playlist", self.can_create.clone())
    }

    fn playlist_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePlaylistHead>, BridgeError> {
        let pages = self.pages.clone();
        self.detail("subscribe_playlist_head", id, move |id| {
            pages.get(id).map(|page| page.head.clone())
        })
    }

    fn playlist_entries(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgePlaylistEntryRow>>, BridgeError> {
        let pages = self.pages.clone();
        self.detail("subscribe_playlist_entries", id, move |id| {
            pages.get(id).map(|page| page.entries.clone())
        })
    }
}

impl PlaylistCommands for FakePlaylists {
    async fn create_playlist(&self, create: PlaylistCreate) -> Result<String, BridgeError> {
        self.line.call("create_playlist", &format!("{create:?}"), || self.create.clone()).await
    }

    async fn edit_playlist(&self, playlist: String, edit: PlaylistEdit) -> Result<(), BridgeError> {
        self.line
            .call("edit_playlist", &format!("{playlist}, {edit:?}"), || self.edit.clone())
            .await
    }
}

impl FakePlaylists {
    fn read<V: Send + 'static>(&self, name: &str, value: V) -> Arc<PulledValues<V>> {
        let read = PullQueue::new(&self.line, name);
        read.owe(Ok(value));
        PulledValues::map(read, std::convert::identity)
    }

    fn detail<V: Send + 'static>(
        &self,
        name: &'static str,
        id: String,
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
            change.expect_answer();
            change.owe(Ok(KeyedDetailDelivery { id: Some(id), value }));
            Ok(())
        });
        set_id(id)?;
        Ok(KeyedDetailQuery { set_id, values: detail_values(read, awaiting) })
    }
}
