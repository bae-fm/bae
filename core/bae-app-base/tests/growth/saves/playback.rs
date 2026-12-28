//! The saves of playback: what plays, its volume, the receivers that bae finds,
//! and the queue.

use crate::library::GrownLibrary;
use crate::playing;
use bae_playback::tables::now::PlaybackNowRow;
use bae_playback::tables::{
    settle_playback_queue, ContextFill, ContextFilled, ManualPlace, PlaybackQueueTables,
    PlaybackResumeRow, ReleaseStart, TracksStart,
};
use bae_playback::{PlaybackChange, QueueEntry, QueueGap, RepeatMode};
use bae_records::test_fixtures::bulk_library;
use bae_records::test_fixtures::long_release::MANY_CREDITS_RELEASE;

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let store = &library.store;
    playing::play(store, &bulk_library::track_id(0)).await;
    let mut now = PlaybackNowRow::new(store.clone()).await.unwrap();
    for change in [PlaybackChange::Volume(0.5), PlaybackChange::Muted(true)] {
        now.apply(&change).await.unwrap();
    }
    now.keep_level().await.unwrap();
    let queue = PlaybackQueueTables::new(store.clone());
    up_next(library, &queue).await;
    for shuffled in [false, true] {
        context(library, &queue, shuffled).await;
    }
    filled(&queue).await;
    settle_playback_queue(store, false).await.unwrap();
}

/// The entries after the one that plays of what the person plays, in order.
async fn upcoming(library: &GrownLibrary) -> Vec<QueueEntry> {
    bae_playback::tables::queue_upcoming(&library.store).await.unwrap()
}

/// Up Next changed: the library's tracks and others added, and an entry moved,
/// removed and skipped to.
async fn up_next(library: &GrownLibrary, queue: &PlaybackQueueTables) {
    queue.add_manual(library.tracks(), ManualPlace::End).await.unwrap();
    let track = || vec![bulk_library::track_id(0)];
    for place in [ManualPlace::Front, ManualPlace::At(2), ManualPlace::End] {
        queue.add_manual(track(), place).await.unwrap();
    }
    let picked = bae_records::TrackList::Picked(track().into_iter().collect());
    queue.add_manual(picked, ManualPlace::End).await.unwrap();
    let entries = bae_playback::tables::queue_value(&library.store).await.unwrap().manual;
    moved(queue, &entries).await;
    queue.remove(entries[3].id.clone()).await.unwrap().unwrap();
    queue.skip_to(entries[4].id.clone()).await.unwrap().unwrap();
    queue.advance().await.unwrap().unwrap();
    queue.clear_manual().await.unwrap();
}

/// The first of `entries` moved to the end and back, and one moved between two
/// others.
async fn moved(queue: &PlaybackQueueTables, entries: &[QueueEntry]) {
    let [first, second, third, .., last] = entries else {
        panic!("the lane has an entry for each album");
    };
    for (entry, gap) in [
        (first, QueueGap::Below(last.id.clone())),
        (first, QueueGap::Above(second.id.clone())),
        (last, QueueGap::Between { above: second.id.clone(), below: third.id.clone() }),
    ] {
        assert!(queue.reorder(entry.id.clone(), gap).await.unwrap().is_some());
    }
}

/// The library's tracks playing, `shuffled` or in their order, and the person
/// changing what comes next.
async fn context(library: &GrownLibrary, queue: &PlaybackQueueTables, shuffled: bool) {
    // Shuffle first, so that the track in the middle of the order without shuffle
    // plays before each of the others.
    queue.set_shuffle(shuffled).await.unwrap();
    library.play_alone(library.holds.albums / 2).await;
    queue.set_repeat(RepeatMode::Context).await.unwrap();
    if shuffled {
        // In the order without shuffle, the playing track is between these two,
        // so the move takes one past it. Another move could put one of them
        // elsewhere in that order, so this one comes first.
        let entries = upcoming(library).await;
        let entry_of = |number: usize| {
            let track = bulk_library::track_id(number as u64);
            entries.iter().find(|entry| entry.track_id == track).expect("the track is queued")
        };
        let (first, last) = (entry_of(0), entry_of(library.holds.albums - 1));
        let gap = QueueGap::Above(last.id.clone());
        assert!(queue.reorder(first.id.clone(), gap).await.unwrap().is_some());
    }
    moved(queue, &upcoming(library).await).await;
    let entries = upcoming(library).await;
    let current = queue.advance().await.unwrap().unwrap();
    queue.skip_to(entries[2].id.clone()).await.unwrap().unwrap();
    queue.step_back(Some(entries[2].id.clone())).await.unwrap().unwrap();
    queue.remove(entries[3].id.clone()).await.unwrap().unwrap();
    queue.wrap().await.unwrap().unwrap();
    queue.set_shuffle(!shuffled).await.unwrap();
    let state = PlaybackResumeRow { current: Some(current), position_ms: Some(1_000) };
    queue.save_playback_state(&state).await.unwrap();
    queue.clear_playback_state().await.unwrap();
    queue.clear_context().await.unwrap();
}

/// The queue filled from each thing that the person can play.
async fn filled(queue: &PlaybackQueueTables) {
    let release = MANY_CREDITS_RELEASE.to_string();
    let tracks = vec![bulk_library::track_id(0), bulk_library::track_id(1)];
    for fill in [
        ContextFill::Release { release_id: release.clone(), start: ReleaseStart::First },
        ContextFill::Release { release_id: release.clone(), start: ReleaseStart::Shuffled },
        ContextFill::Releases(vec![release, bulk_library::release_id(0)]),
        ContextFill::Tracks { tracks: tracks.into(), start: TracksStart::Shuffled },
        ContextFill::LibraryShuffled,
    ] {
        assert!(matches!(queue.fill(fill).await.unwrap(), ContextFilled::Playing { .. }));
    }
}
