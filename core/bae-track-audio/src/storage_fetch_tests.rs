use super::*;

const PLAYING: u64 = 1;
const PRELOAD: u64 = 2;

/// Fetches whose playing track is "track-1", reading from `PLAYING`.
fn playing() -> Arc<StorageFetches> {
    let fetches = Arc::new(StorageFetches::new());
    fetches.set_foreground(vec![PLAYING], "track-1");
    fetches
}

/// Tell that `read` fetches from storage, as coven's reporting closure does.
fn tell(read: &FetchProgress) {
    read.waits_for_storage();
}

fn waits(track_id: &str, waits_for: StorageWaitFor) -> Option<StorageWait> {
    Some(StorageWait { track_id: track_id.to_string(), waits_for })
}

/// The playing track counts as fetching from storage from the moment coven
/// reports that one of its reads fetches until the last such read ends.
#[test]
fn the_playing_track_fetches_while_its_reads_from_storage_run() {
    let fetches = playing();
    let told = fetches.subscribe();

    let first = fetches.read(PLAYING, false);
    let second = fetches.read(PLAYING, false);
    assert_eq!(
        told.waiting(),
        waits("track-1", StorageWaitFor::Read),
        "a read that coven has not reported as fetching may be served from the cache"
    );
    tell(&first);
    tell(&second);
    assert_eq!(told.waiting(), waits("track-1", StorageWaitFor::Fetch));

    drop(first);
    assert_eq!(told.waiting(), waits("track-1", StorageWaitFor::Fetch));
    drop(second);
    assert_eq!(told.waiting(), None);
}

/// A read of a stream that has fetched waits for a fetch from its start: it
/// waits behind an earlier one or behind coven's own read-ahead.
#[test]
fn a_read_of_a_stream_that_fetched_waits_for_a_fetch_from_its_start() {
    let fetches = playing();
    let told = fetches.subscribe();

    let read = fetches.read(PLAYING, true);
    assert_eq!(told.waiting(), waits("track-1", StorageWaitFor::Fetch));
    drop(read);
    assert_eq!(told.waiting(), None);
}

/// A lost fetch counts as lost while the next try runs, until its mark goes.
#[test]
fn a_lost_fetch_outlasts_the_reads_after_it() {
    let fetches = playing();
    let told = fetches.subscribe();

    let lost = fetches.lost(PLAYING);
    let read = fetches.read(PLAYING, false);
    tell(&read);
    assert_eq!(told.waiting(), waits("track-1", StorageWaitFor::LostFetch));
    drop(lost);
    assert_eq!(told.waiting(), waits("track-1", StorageWaitFor::Fetch));
}

/// A preload's reads are not the playing track's.
#[test]
fn a_preloads_reads_are_not_the_playing_tracks() {
    let fetches = playing();
    let told = fetches.subscribe();

    let preload = fetches.read(PRELOAD, false);
    tell(&preload);

    assert_eq!(told.waiting(), None);
}

/// A track's reads count as the playing track's from the moment it becomes
/// the playing track, the ones already running included.
#[test]
fn a_track_that_becomes_the_playing_one_brings_its_running_reads() {
    let fetches = playing();
    let told = fetches.subscribe();

    let next = fetches.read(PRELOAD, false);
    tell(&next);
    assert_eq!(told.waiting(), None);

    fetches.set_foreground(vec![PRELOAD], "track-2");
    assert_eq!(told.waiting(), waits("track-2", StorageWaitFor::Fetch));
}
