//! The service's queue over real queue tables. Tracks are named in the tests
//! (`"t1"`) and stored under UUIDs, which coven requires of a synced row; the
//! fixture maps between the two.

use super::*;
use crate::tables::{ContextFill, ReleaseStart};
use bae_store::Store;
use std::collections::HashMap;

pub(super) struct Fixture {
    pub(super) _home: bae_util::test_files::TestFolder,
    pub(super) db: Store,
    pub(super) queue: PlaybackQueue,
    pub(super) ids: HashMap<String, String>,
    pub(super) names: HashMap<String, String>,
}

/// A library holding `releases`, each `(release name, track names)` with its
/// tracks in that order, and an empty queue over it.
pub(super) async fn fixture(releases: &[(&str, &[&str])]) -> Fixture {
    use bae_records::{DbAlbum, DbAlbumPerson, DbPerson, DbRelease, DbReleaseMedium, DbTrack};
    let home = bae_util::test_files::TestFolder::new();
    let db =
        Store::new_test(crate::TEST_SCHEMA, home.path(), std::sync::Arc::new(coven::SystemClock))
            .await;
    let records = bae_records::test_fixtures::test_records(&db);
    let artist = DbPerson {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        name: "Artist Name".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    };
    records.insert_person(&artist).await.unwrap();
    let mut ids = HashMap::new();
    for (release_name, track_names) in releases {
        let release_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
        ids.insert(release_name.to_string(), release_id.clone());
        let album = DbAlbum::new_test("Album Title", &coven::UuidIds);
        records.insert_album(&album).await.unwrap();
        records.insert_album_person(&DbAlbumPerson::new_test(&album.id, &artist.id)).await.unwrap();
        records.insert_release(&DbRelease::new_test(&album.id, &release_id)).await.unwrap();
        records.insert_release_medium(&DbReleaseMedium::new_test(&release_id)).await.unwrap();
        for (index, name) in track_names.iter().enumerate() {
            let track_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
            ids.insert(name.to_string(), track_id.clone());
            let number = u32::try_from(index + 1).unwrap();
            records
                .insert_track(&DbTrack::new_test(&release_id, &track_id, "Track Title", number))
                .await
                .unwrap();
        }
    }
    let names = ids.iter().map(|(name, id)| (id.clone(), name.clone())).collect();
    Fixture {
        _home: home,
        queue: PlaybackQueue::new(crate::tables::PlaybackQueueTables::new(db.clone())),
        db,
        ids,
        names,
    }
}

/// One release `r1` holding `tracks`.
pub(super) async fn release(tracks: &[&str]) -> Fixture {
    fixture(&[("r1", tracks)]).await
}

/// `r1` holding `tracks`, the context lane's, and `r2` holding `manual`, the
/// tracks the tests queue in Up Next.
pub(super) async fn release_and_manual(tracks: &[&str], manual: &[&str]) -> Fixture {
    fixture(&[("r1", tracks), ("r2", manual)]).await
}

impl Fixture {
    pub(super) fn id(&self, name: &str) -> String {
        self.ids[name].clone()
    }

    pub(super) fn ids(&self, names: &[&str]) -> Vec<String> {
        names.iter().map(|name| self.id(name)).collect()
    }

    pub(super) fn name(&self, id: &str) -> String {
        self.names[id].clone()
    }

    /// Play `r1` from where `start` says.
    pub(super) async fn play(&mut self, start: ReleaseStart) -> String {
        self.play_fill(ContextFill::Release { release_id: self.id("r1"), start }).await
    }

    /// Play `r1` from the named track.
    pub(super) async fn play_from(&mut self, track: &str) -> String {
        self.play(ReleaseStart::Track(self.id(track))).await
    }

    pub(super) async fn play_fill(&mut self, fill: ContextFill) -> String {
        match self.queue.play(fill).await.unwrap() {
            crate::tables::ContextFilled::Playing { current, .. } => self.name(&current.track_id),
            other => panic!("the fill plays nothing: {other:?}"),
        }
    }

    pub(super) async fn add(&mut self, tracks: &[&str]) {
        self.queue.add_to_queue(self.ids(tracks)).await.unwrap();
    }

    pub(super) async fn value(&self) -> crate::ResolvedQueueSnapshot {
        crate::tables::queue_value(&self.db).await.unwrap()
    }

    /// Up Next's entries then the context lane's upcoming ones.
    pub(super) async fn upcoming_entries(&self) -> Vec<QueueEntry> {
        let value = self.value().await;
        let context = crate::tables::queue_upcoming(&self.db).await.unwrap();
        value
            .manual
            .into_iter()
            .chain(context)
            .map(|item| QueueEntry {
                id: item.entry_id.parse().unwrap(),
                track_id: item.track.track_id,
            })
            .collect()
    }

    /// The flat play order after the current track, by name.
    pub(super) async fn upcoming(&self) -> Vec<String> {
        self.upcoming_entries().await.iter().map(|entry| self.name(&entry.track_id)).collect()
    }

    /// The current track then the upcoming ones, by name.
    pub(super) async fn full_order(&self) -> Vec<String> {
        let mut order = vec![self.current()];
        order.extend(self.upcoming().await);
        order
    }

    pub(super) fn current(&self) -> String {
        self.name(self.queue.current_track_id().expect("a current track"))
    }

    pub(super) fn current_name(&self) -> Option<String> {
        self.queue.current_track_id().map(|id| self.name(id))
    }

    /// Every track of the context lane, played or not, by name.
    pub(super) async fn context_order(&self) -> Vec<String> {
        crate::tables::PlaybackQueueTables::new(self.db.clone())
            .context_order()
            .await
            .unwrap()
            .iter()
            .map(|id| self.name(id))
            .collect()
    }

    pub(super) async fn manual_ids(&self) -> Vec<QueueEntryId> {
        self.value().await.manual.iter().map(|item| item.entry_id.parse().unwrap()).collect()
    }

    /// The first upcoming entry playing the named track.
    pub(super) async fn entry(&self, track: &str) -> QueueEntryId {
        let id = self.id(track);
        self.upcoming_entries()
            .await
            .into_iter()
            .find(|entry| entry.track_id == id)
            .expect("the track is upcoming")
            .id
    }

    pub(super) async fn next(&mut self) -> Option<String> {
        match self.queue.next_entry().await.unwrap() {
            NextEntry::Play(track) | NextEntry::RepeatCurrent(track) => Some(self.name(&track)),
            NextEntry::Stop => None,
        }
    }

    pub(super) async fn previous(&mut self, at_ms: i64) -> Option<String> {
        match self.queue.previous_action(TrackTime::from_millis(at_ms)).await.unwrap() {
            PreviousAction::PlayPrevious(track) => Some(self.name(&track)),
            PreviousAction::RestartCurrent => None,
        }
    }

    /// Everything the queue screens and the tables show, to tell that an
    /// operation changed nothing.
    pub(super) async fn shown(&self) -> (crate::ResolvedQueueSnapshot, Vec<String>, Vec<String>) {
        (self.value().await, self.upcoming().await, self.context_order_or_empty().await)
    }

    pub(super) async fn context_order_or_empty(&self) -> Vec<String> {
        self.context_order().await
    }
}

pub(super) fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

pub(super) fn sorted(mut names: Vec<String>) -> Vec<String> {
    names.sort();
    names
}

#[tokio::test]
async fn test_add_to_queue_fills_manual_lane() {
    let mut f = release(&["a", "b", "c"]).await;
    f.add(&["a", "b", "c"]).await;
    assert_eq!(f.upcoming().await, names(&["a", "b", "c"]));
}

#[tokio::test]
async fn test_add_to_queue_gives_duplicates_distinct_ids() {
    let mut f = release(&["a"]).await;
    f.add(&["a", "a"]).await;
    let ids = f.manual_ids().await;
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0].clone(), ids[1].clone(), "duplicate tracks get distinct ids");
}

/// A track the library does not hold is left out, and the count says so.
#[tokio::test]
async fn test_add_to_queue_leaves_out_tracks_the_library_lacks() {
    let mut f = release(&["a"]).await;
    let added = f
        .queue
        .add_to_queue(vec![f.id("a"), coven::IdSource::new_id(&coven::UuidIds).to_string()])
        .await
        .unwrap();
    assert_eq!(added, 1);
    assert_eq!(f.upcoming().await, names(&["a"]));
}

#[tokio::test]
async fn test_add_next_preserves_order() {
    let mut f = release(&["a", "b", "x"]).await;
    f.add(&["x"]).await;
    f.queue.add_next(f.ids(&["a", "b"])).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["a", "b", "x"]));
}

/// Picked tracks go into Up Next in the order their release lists them,
/// whatever order the picks came in, at the end and at the front.
#[tokio::test]
async fn picked_tracks_go_into_up_next_in_their_release_s_order() {
    let mut f = release(&["a", "b", "c", "x"]).await;
    f.add(&["x"]).await;
    let picked =
        |names: &[&str]| bae_records::TrackList::Picked(f.ids(names).into_iter().collect());
    let (at_end, at_front) = (picked(&["c", "a"]), picked(&["b", "a"]));

    f.queue.add_to_queue(at_end).await.unwrap();
    f.queue.add_next(at_front).await.unwrap();

    assert_eq!(f.upcoming().await, names(&["a", "b", "x", "a", "c"]));
}

#[tokio::test]
async fn test_remove_by_entry_id() {
    let mut f = release(&["a", "b", "c"]).await;
    f.add(&["a", "b", "c"]).await;
    let b_id = f.manual_ids().await[1].clone();
    let removed = f.queue.remove(b_id).await.unwrap();
    assert_eq!(removed.map(|e| f.name(&e.track_id)), Some("b".into()));
    assert_eq!(f.upcoming().await, names(&["a", "c"]));
}

/// The same track enqueued twice, removing one instance by its id leaves the
/// other instance — and its id — intact.
#[tokio::test]
async fn test_remove_one_duplicate_keeps_the_other() {
    let mut f = release(&["dup"]).await;
    f.add(&["dup", "dup"]).await;
    let ids = f.manual_ids().await;
    let removed = f.queue.remove(ids[0].clone()).await.unwrap().expect("first instance removed");
    assert_eq!(removed.id, ids[0].clone());
    assert_eq!(f.manual_ids().await, vec![ids[1].clone()], "the other instance's id survives");
}

#[tokio::test]
async fn test_remove_unknown_id_is_noop() {
    let mut f = release(&["a"]).await;
    f.add(&["a"]).await;
    let before = f.shown().await;
    assert_eq!(f.queue.remove(QueueEntryId::Manual(i64::MAX)).await.unwrap(), None);
    assert_eq!(f.upcoming().await, names(&["a"]));
    assert_eq!(f.shown().await, before, "an unknown id changes nothing");
}

#[tokio::test]
async fn test_reorder_forward() {
    let mut f = release(&["a", "b", "c", "d"]).await;
    f.add(&["a", "b", "c", "d"]).await;
    let ids = f.manual_ids().await;
    assert!(f.queue.reorder(ids[0].clone(), QueueLane::Manual, 1).await.unwrap());
    assert_eq!(f.upcoming().await, names(&["b", "a", "c", "d"]));
}

#[tokio::test]
async fn test_reorder_to_end() {
    let mut f = release(&["a", "b", "c", "d"]).await;
    f.add(&["a", "b", "c", "d"]).await;
    let ids = f.manual_ids().await;
    f.queue.reorder(ids[0].clone(), QueueLane::Manual, 3).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["b", "c", "d", "a"]));
}

#[tokio::test]
async fn test_reorder_backward() {
    let mut f = release(&["a", "b", "c", "d"]).await;
    f.add(&["a", "b", "c", "d"]).await;
    let ids = f.manual_ids().await;
    f.queue.reorder(ids[2].clone(), QueueLane::Manual, 0).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["c", "a", "b", "d"]));
}

/// A reorder over a lane with gaps — entries removed from between — keeps
/// every survivor's place.
#[tokio::test]
async fn test_reorder_across_gaps() {
    let mut f = release(&["a", "b", "c", "d", "e"]).await;
    f.add(&["a", "b", "c", "d", "e"]).await;
    let ids = f.manual_ids().await;
    f.queue.remove(ids[1].clone()).await.unwrap();
    f.queue.remove(ids[3].clone()).await.unwrap();
    f.queue.reorder(ids[0].clone(), QueueLane::Manual, 1).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["c", "a", "e"]));
    f.queue.reorder(ids[4].clone(), QueueLane::Manual, 0).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["e", "c", "a"]));
}

#[tokio::test]
async fn test_reorder_to_its_own_place_is_noop() {
    let mut f = release(&["a", "b", "c"]).await;
    f.add(&["a", "b", "c"]).await;
    let ids = f.manual_ids().await;
    f.queue.reorder(ids[1].clone(), QueueLane::Manual, 1).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["a", "b", "c"]));
}

#[tokio::test]
async fn test_reorder_unknown_source_is_noop() {
    let mut f = release(&["a", "b"]).await;
    f.add(&["a", "b"]).await;
    assert!(!f.queue.reorder(QueueEntryId::Manual(i64::MAX), QueueLane::Manual, 0).await.unwrap());
    assert_eq!(f.upcoming().await, names(&["a", "b"]));
}

#[tokio::test]
async fn test_clear_up_next_empties_manual_keeps_context() {
    let mut f = release_and_manual(&["t1", "t2", "t3"], &["m1", "m2"]).await;
    f.play_from("t1").await;
    f.add(&["m1", "m2"]).await;
    f.queue.clear_up_next().await.unwrap();
    assert_eq!(f.upcoming().await, names(&["t2", "t3"]));
}

#[tokio::test]
async fn test_skip_to_manual_drains_prefix() {
    let mut f = release(&["a", "b", "c", "d"]).await;
    f.add(&["a", "b", "c", "d"]).await;
    let c_id = f.manual_ids().await[2].clone();
    let entry = f.queue.skip_to(c_id).await.unwrap();
    assert_eq!(entry.map(|e| f.name(&e.track_id)), Some("c".into()));
    assert_eq!(f.upcoming().await, names(&["d"]));
    assert_eq!(f.current(), "c");
}

#[tokio::test]
async fn test_skip_to_unknown_id_is_noop() {
    let mut f = release(&["a"]).await;
    f.add(&["a"]).await;
    assert_eq!(f.queue.skip_to(QueueEntryId::Manual(i64::MAX)).await.unwrap(), None);
    assert_eq!(f.upcoming().await, names(&["a"]));
}

/// Removing one of a track's two context entries by its id leaves the other,
/// with its id, where it was.
#[tokio::test]
async fn test_remove_one_context_duplicate_keeps_the_other() {
    let mut f = release(&["a1", "a2"]).await;
    f.play_fill(ContextFill::Releases(vec![f.id("r1"), f.id("r1")])).await;
    let upcoming = f.upcoming_entries().await;
    assert_eq!(f.upcoming().await, names(&["a2", "a1", "a2"]));
    let removed =
        f.queue.remove(upcoming[0].id.clone()).await.unwrap().expect("the first a2 removed");
    assert_eq!(removed, upcoming[0]);
    assert_eq!(f.upcoming_entries().await, upcoming[1..].to_vec());
}

/// The queue lives in its tables, so a queue taken up again over them — a
/// restart — has the same lanes in the same order, the same playing track
/// and the same history: a shuffled lane keeps the order it was shuffled in.
#[tokio::test]
async fn test_restore_takes_up_the_stored_order() {
    let mut f = release_and_manual(&["t1", "t2", "t3", "t4", "t5"], &["m1"]).await;
    f.play(ReleaseStart::Shuffled).await;
    f.next().await;
    f.next().await;
    f.add(&["m1"]).await;
    f.queue.set_repeat_mode(RepeatMode::Context).await.unwrap();
    let current = f.queue.current().cloned();
    let lane = f.context_order().await;
    let value = f.value().await;

    let mut restored = PlaybackQueue::new(crate::tables::PlaybackQueueTables::new(f.db.clone()));
    let start = crate::tables::playback_start(&f.db).await.unwrap();
    restored.take_up_repeat(start.repeat);
    restored.take_up_current(current.clone());
    f.queue = restored;

    assert_eq!(f.queue.current().cloned(), current);
    assert_eq!(f.queue.repeat_mode(), RepeatMode::Context);
    assert_eq!(f.context_order().await, lane, "the shuffled order survives");
    assert_eq!(f.value().await, value);
    assert!(f.value().await.status.has_previous, "the history survives");
    assert_eq!(f.previous(1_000).await.as_deref(), Some(lane[1].as_str()));
}

#[tokio::test]
async fn test_skip_to_context_tail_moves_cursor() {
    let mut f = release(&["t1", "t2", "t3", "t4"]).await;
    f.play_from("t1").await;
    let t3 = f.entry("t3").await;
    let entry = f.queue.skip_to(t3).await.unwrap();
    assert_eq!(entry.map(|e| f.name(&e.track_id)), Some("t3".into()));
    assert_eq!(f.current(), "t3");
    assert_eq!(f.upcoming().await, names(&["t4"]));
}

#[tokio::test]
async fn test_remove_context_tail_entry() {
    let mut f = release(&["t1", "t2", "t3"]).await;
    f.play_from("t1").await;
    let t2 = f.entry("t2").await;
    let removed = f.queue.remove(t2).await.unwrap();
    assert_eq!(removed.map(|e| f.name(&e.track_id)), Some("t2".into()));
    assert_eq!(f.upcoming().await, names(&["t3"]));
}

#[tokio::test]
async fn test_reorder_context_tail_keeps_cursor() {
    let mut f = release(&["t1", "t2", "t3", "t4"]).await;
    f.play_from("t1").await;
    let t3 = f.entry("t3").await;
    f.queue.reorder(t3, QueueLane::Context, 0).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["t3", "t2", "t4"]));
    assert_eq!(f.current(), "t1", "the playing track stays playing");
}

/// Moving the playing context row carries it: what follows it afterwards is
/// what follows its new place.
#[tokio::test]
async fn test_reorder_of_the_playing_context_row_moves_the_cursor_with_it() {
    let mut f = release(&["t1", "t2", "t3", "t4"]).await;
    f.play_from("t2").await;
    let playing = f.queue.current().unwrap().id.clone();
    f.queue.reorder(playing, QueueLane::Context, 1).await.unwrap();
    assert_eq!(f.context_order().await, names(&["t1", "t3", "t2", "t4"]));
    assert_eq!(f.upcoming().await, names(&["t4"]));
    assert_eq!(f.previous(1_000).await, Some("t3".into()));
}

#[tokio::test]
async fn test_reorder_cross_lane_is_noop() {
    let mut f = release_and_manual(&["t1", "t2"], &["m1"]).await;
    f.play_from("t1").await;
    f.add(&["m1"]).await;
    let manual = f.manual_ids().await[0].clone();
    assert!(!f.queue.reorder(manual, QueueLane::Context, 0).await.unwrap());
    assert_eq!(f.upcoming().await, names(&["m1", "t2"]));
}

#[tokio::test]
async fn test_insert_at_middle() {
    let mut f = release(&["a", "b", "c", "x", "y"]).await;
    f.add(&["a", "b", "c"]).await;
    f.queue.insert_at(1, f.ids(&["x", "y"])).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["a", "x", "y", "b", "c"]));
}

#[tokio::test]
async fn test_insert_at_beyond_end_clamps() {
    let mut f = release(&["a", "x"]).await;
    f.add(&["a"]).await;
    f.queue.insert_at(999, f.ids(&["x"])).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["a", "x"]));
}

/// Removing the playing context row clears the current entry, and the row
/// after it is still the one that plays next: no track is passed over.
#[tokio::test]
async fn test_removing_the_playing_context_row_keeps_the_next_one_upcoming() {
    let mut f = release(&["t1", "t2", "t3"]).await;
    f.play_from("t2").await;
    let playing = f.queue.current().unwrap().id.clone();

    f.queue.remove(playing).await.unwrap();

    assert_eq!(f.current_name(), None, "removing the playing row clears current");
    assert_eq!(f.upcoming().await, names(&["t3"]), "t3 still plays next");
    assert_eq!(f.next().await, Some("t3".into()));
    assert_eq!(f.previous(1_000).await, Some("t1".into()));
}

/// The library deleting the playing track forgets it as current; the queue's
/// rows of it left with the track.
#[tokio::test]
async fn test_forget_deleted_current() {
    let mut f = release(&["t1", "t2"]).await;
    f.play_from("t1").await;
    let other: std::collections::HashSet<String> = [f.id("t2")].into();
    assert!(!f.queue.forget_deleted_current(&other));
    assert_eq!(f.current(), "t1");
    let playing: std::collections::HashSet<String> = [f.id("t1")].into();
    assert!(f.queue.forget_deleted_current(&playing));
    assert_eq!(f.current_name(), None);
}

/// The value keeps the two lanes separate: Up Next is its own list, the
/// context is its not-yet-played tail.
#[tokio::test]
async fn test_value_keeps_manual_and_context_separate() {
    let mut f = release_and_manual(&["t1", "t2", "t3"], &["m1", "m2"]).await;
    f.play_from("t1").await;
    f.add(&["m1", "m2"]).await;

    let value = f.value().await;
    let manual: Vec<String> = value.manual.iter().map(|i| f.name(&i.track.track_id)).collect();
    assert_eq!(manual, names(&["m1", "m2"]));
    let context = value.status.context.expect("a release is playing");
    assert_eq!(
        crate::tables::queue_upcoming(&f.db)
            .await
            .unwrap()
            .iter()
            .map(|i| f.name(&i.track.track_id))
            .collect::<Vec<_>>(),
        names(&["t2", "t3"])
    );
    assert!(!value.status.shuffled);
    assert_eq!(
        context,
        crate::ResolvedContext::Release(crate::ResolvedRelease {
            release_id: f.id("r1"),
            album_title: Some("Album Title".to_string()),
        })
    );
}

/// No context → no context section; Up Next still shows on its own.
#[tokio::test]
async fn test_value_with_no_context() {
    let mut f = release(&["m1", "m2"]).await;
    f.add(&["m1", "m2"]).await;
    let value = f.value().await;
    assert!(value.status.context.is_none());
    assert_eq!(value.manual.len(), 2);
    assert!(value.status.has_next);
    assert!(!value.status.has_previous);
}

#[tokio::test]
async fn test_has_next_and_has_previous() {
    let mut f = release(&["t1", "t2"]).await;
    let empty = f.value().await;
    assert!(!empty.status.has_next && !empty.status.has_previous);
    f.play_from("t1").await;
    let first = f.value().await;
    assert!(first.status.has_next && !first.status.has_previous);
    f.next().await;
    let last = f.value().await;
    assert!(!last.status.has_next && last.status.has_previous);
    f.queue.set_repeat_mode(RepeatMode::Context).await.unwrap();
    assert!(f.value().await.status.has_next, "repeat always has a next track");
}

/// The value counts Up Next and says whether anything is to play after the
/// playing track: nothing before a release plays, its tail while it plays,
/// nothing once its last track plays, and an entry added to Up Next.
#[tokio::test]
async fn test_value_counts_up_next_and_says_whether_the_queue_is_empty() {
    let mut f = release(&["t1", "t2"]).await;
    let empty = f.value().await;
    assert_eq!((empty.status.up_next_count, empty.status.is_empty), (0, true));
    f.play_from("t1").await;
    let first = f.value().await;
    assert_eq!((first.status.up_next_count, first.status.is_empty), (0, false), "t2 is upcoming");
    f.next().await;
    let last = f.value().await;
    assert_eq!((last.status.up_next_count, last.status.is_empty), (0, true), "nothing follows t2");
    f.add(&["t1"]).await;
    let added = f.value().await;
    assert_eq!((added.status.up_next_count, added.status.is_empty), (1, false));
}

/// The upcoming tracks are a list in the lane's order: a window holds its
/// limit of rows from a row's key on, each with its key, the count is its own
/// read, and a jump reads the key at a position and counts the rows before
/// it. The playing track and the ones before it are never in it.
#[tokio::test]
async fn test_a_window_reads_the_lane_after_the_playing_track_from_a_key() {
    use bae_store::ListWindow;
    let tracks: Vec<String> = (0..130).map(|i| format!("t{i:03}")).collect();
    let refs: Vec<&str> = tracks.iter().map(String::as_str).collect();
    let mut f = release(&refs).await;
    f.play_from("t010").await;
    let upcoming = &tracks[11..];

    let mut top = crate::tables::subscribe_upcoming_window(&f.db, false, ListWindow::top(3));
    let first = top.next_inline().await.expect("the query stays open").result.unwrap();
    let names = |read: &bae_store::WindowRead<crate::QueueItem>| -> Vec<String> {
        read.rows.iter().map(|(item, _key)| f.name(&item.track.track_id)).collect()
    };
    assert_eq!(names(&first), upcoming[..3].to_vec());

    // A window from the key of the fourth row reads on from that row.
    let fourth = crate::tables::upcoming_key_at(&f.db, false, 3).await.unwrap().expect("a key");
    let mut next = crate::tables::subscribe_upcoming_window(
        &f.db,
        false,
        ListWindow { from: Some(fourth.clone()), limit: 2 },
    );
    let second = next.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(names(&second), upcoming[3..5].to_vec());
    assert_eq!(second.rows[0].1, fourth);

    let mut count = crate::tables::subscribe_upcoming_count(&f.db, false);
    assert_eq!(count.next_inline().await.expect("the query stays open").unwrap(), 119);

    // A jump: the key at a position starts a window there, and the number of
    // rows before the key is the position.
    let at = crate::tables::upcoming_key_at(&f.db, false, 100).await.unwrap().expect("a key");
    let mut jumped = crate::tables::subscribe_upcoming_window(
        &f.db,
        false,
        ListWindow { from: Some(at.clone()), limit: 20 },
    );
    let read = jumped.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(
        names(&read),
        upcoming[100..119].to_vec(),
        "a window past the end holds what remains"
    );
    let mut position = crate::tables::subscribe_upcoming_position(&f.db, false, at);
    assert_eq!(position.next_inline().await.expect("the query stays open").result.unwrap(), 100);
    assert_eq!(
        crate::tables::upcoming_key_at(&f.db, false, 5_000).await.unwrap(),
        crate::tables::upcoming_key_at(&f.db, false, 118).await.unwrap(),
        "a position past the end has the last row's key"
    );
}

/// With shuffle on the lane reads in its shuffled order, which the upcoming
/// list follows; turning it off reads the lane's own order again.
#[tokio::test]
async fn test_upcoming_windows_follow_the_order_the_lane_reads_in() {
    let tracks: Vec<String> = (0..40).map(|i| format!("t{i:02}")).collect();
    let refs: Vec<&str> = tracks.iter().map(String::as_str).collect();
    let mut f = release(&refs).await;
    f.play_from("t00").await;
    f.queue.set_shuffle(true).await.unwrap();
    let shuffled = f.upcoming().await;
    assert_ne!(shuffled, tracks[1..].to_vec(), "shuffling reorders the tail");

    let read = |shuffled_order| {
        let mut window = crate::tables::subscribe_upcoming_window(
            &f.db,
            shuffled_order,
            bae_store::ListWindow::top(100),
        );
        async move { window.next_inline().await.expect("the query stays open").result.unwrap() }
    };
    let names = |read: bae_store::WindowRead<crate::QueueItem>| -> Vec<String> {
        read.rows.iter().map(|(item, _key)| f.name(&item.track.track_id)).collect()
    };
    assert_eq!(names(read(true).await), shuffled);
    assert_eq!(names(read(false).await), tracks[1..].to_vec());
}

/// Reordering a context entry with `before = None` moves it to the end of the
/// lane while the playing track stays playing.
#[tokio::test]
async fn test_reorder_context_to_end() {
    let mut f = release(&["t1", "t2", "t3", "t4"]).await;
    f.play_from("t1").await;
    let t2 = f.entry("t2").await;
    f.queue.reorder(t2, QueueLane::Context, u64::MAX).await.unwrap();
    assert_eq!(f.upcoming().await, names(&["t3", "t4", "t2"]));
    assert_eq!(f.current(), "t1");
}

/// The queue screens follow a play's fill, Clear Up Next and Clear playing
/// from, which are bulk writes, as they follow every other change: each
/// reaches the live queries reading the lanes.
#[tokio::test]
async fn test_the_queue_screens_follow_a_play_and_the_clears() {
    let mut f = release_and_manual(&["t1", "t2", "t3"], &["m1"]).await;
    let mut status = crate::tables::subscribe_queue_status(&f.db);
    let mut up_next = crate::tables::subscribe_up_next(&f.db);
    let mut upcoming = crate::tables::subscribe_upcoming_count(&f.db, false);
    macro_rules! status_until {
        ($check:expr) => {
            tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
                loop {
                    let read = status.next_inline().await.expect("the query stays open").unwrap();
                    if $check(&read) {
                        break;
                    }
                }
            })
            .await
            .expect("the queue status follows the write")
        };
    }
    macro_rules! up_next_until {
        ($check:expr) => {
            tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
                loop {
                    let read = up_next.next_inline().await.expect("the query stays open").unwrap();
                    if $check(&read) {
                        break;
                    }
                }
            })
            .await
            .expect("Up Next follows the write")
        };
    }
    macro_rules! upcoming_until {
        ($total:expr) => {
            tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
                loop {
                    let read = upcoming.next_inline().await.expect("the query stays open").unwrap();
                    if read == $total {
                        break;
                    }
                }
            })
            .await
            .expect("the upcoming count follows the write")
        };
    }
    upcoming_until!(0);

    f.play_from("t1").await;
    upcoming_until!(2);
    f.add(&["m1"]).await;
    up_next_until!(|read: &Vec<crate::QueueItem>| read.len() == 1);
    status_until!(|read: &crate::QueueStatus| read.up_next_count == 1);

    f.queue.clear_up_next().await.unwrap();
    up_next_until!(|read: &Vec<crate::QueueItem>| read.is_empty());
    status_until!(|read: &crate::QueueStatus| read.up_next_count == 0 && read.context.is_some());

    f.queue.clear_playing_from().await.unwrap();
    upcoming_until!(0);
    status_until!(|read: &crate::QueueStatus| read.context.is_none());
}

/// A reorder answers whether it moved its entry: a move of entries the queue
/// holds, in Up Next or in the context lane, moved; one naming an entry the
/// queue no longer holds moved nothing.
#[tokio::test]
async fn each_reorder_answers_whether_it_moved() {
    let mut f = release_and_manual(&["t1", "t2", "t3", "t4"], &["m1", "m2", "m3"]).await;
    f.play_from("t1").await;
    f.add(&["m1", "m2", "m3"]).await;

    let manual = f.manual_ids().await;
    assert!(f.queue.reorder(manual[2].clone(), QueueLane::Manual, 0).await.unwrap());
    let t4 = f.entry("t4").await;
    assert!(f.queue.reorder(t4, QueueLane::Context, 0).await.unwrap());
    assert!(
        !f.queue.reorder(QueueEntryId::Manual(i64::MAX), QueueLane::Manual, 0).await.unwrap(),
        "a refused reorder moves nothing"
    );
}

/// When a write moves rows after a window of the upcoming list that its
/// limit cut short, coven does not rerun that window, and reruns a window
/// whose rows the write moved.
#[tokio::test]
async fn test_a_reorder_reruns_only_the_window_that_holds_its_rows() {
    use bae_store::ListWindow;
    let tracks: Vec<String> = (0..60).map(|i| format!("t{i:02}")).collect();
    let refs: Vec<&str> = tracks.iter().map(String::as_str).collect();
    let mut f = release(&refs).await;
    f.play_from("t00").await;

    let split = crate::tables::upcoming_key_at(&f.db, false, 30).await.unwrap().expect("a key");
    let mut lower = crate::tables::subscribe_upcoming_window(&f.db, false, ListWindow::top(30));
    let mut upper = crate::tables::subscribe_upcoming_window(
        &f.db,
        false,
        ListWindow { from: Some(split), limit: 100 },
    );
    for window in [&mut lower, &mut upper] {
        window.next_inline().await.expect("the query stays open").result.unwrap();
    }

    let t50 = f.entry("t50").await;
    f.queue.reorder(t50, QueueLane::Context, 44).await.unwrap();
    assert!(upper.is_marked_for_rerun(), "the rows moved inside the upper window");
    assert!(!lower.is_marked_for_rerun(), "the rows moved after the lower window's last row");
}
