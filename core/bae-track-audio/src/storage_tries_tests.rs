use super::*;
use crate::storage_fetch::StorageFetches;
use bae_audio::sparse_buffer::{create_sparse_buffer, SharedSparseBuffer};
use coven::{FixedClock, StorageFailure};
use std::pin::{pin, Pin};
use std::sync::Arc;
use std::task::{Context, Poll, Waker};
use std::time::SystemTime;

/// What `future` returns when it is done now, and `None` while it waits.
fn now<F: Future>(future: Pin<&mut F>) -> Option<F::Output> {
    match future.poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(output) => Some(output),
        Poll::Pending => None,
    }
}

fn secs(seconds: u64) -> Duration {
    Duration::from_secs(seconds)
}

/// Tries for a playback that plays, over an open stream of a stored file, with
/// the clock that times them and the storage fetches that hear whether the
/// person listens.
fn playing() -> (StorageTries, Arc<FixedClock>, Arc<StorageFetches>) {
    let clock = Arc::new(FixedClock::new(SystemTime::UNIX_EPOCH));
    let listener = Arc::new(StorageFetches::new());
    listener.set_listened(true);
    let tries = StorageTries::new(clock.clone(), Some(listener.listened()));
    tries.begin_stream(true);
    (tries, clock, listener)
}

/// Tries for a stream's client, over an open stream of a file that is `stored`
/// or on this device, with the clock that times them.
fn client(stored: bool) -> (StorageTries, Arc<FixedClock>) {
    let clock = Arc::new(FixedClock::new(SystemTime::UNIX_EPOCH));
    let tries = StorageTries::new(clock.clone(), None);
    tries.begin_stream(stored);
    (tries, clock)
}

/// A fetch that failed as its connection broke.
fn failed() -> Lost {
    Lost::Failed(DbError::from(from_storage(StorageFailure::Network)))
}

/// A read that storage never answers.
fn hangs() -> impl Future<Output = Result<Vec<u8>, coven::FileReadError>> {
    std::future::pending()
}

/// Where a test tells of a read's bytes, as coven does, and the read's
/// progress.
struct Told {
    here: watch::Sender<Option<u64>>,
    progress: FetchProgress,
}

impl Told {
    /// Of a read that waits.
    fn nothing() -> Self {
        let here = watch::Sender::new(None);
        let progress = FetchProgress::of(&here);
        Self { here, progress }
    }

    /// The read fetches from storage, and has `bytes`.
    fn of(&self, bytes: u64) {
        self.here.send_replace(Some(bytes));
    }
}

/// Bring bytes to `tries`, as a read that ends does.
fn bring_bytes(tries: &StorageTries) {
    let told = Told::nothing();
    let read = pin!(tries.unless_lost(std::future::ready(Ok(vec![1])), &told.progress));
    assert!(matches!(now(read), Some(Ok(bytes)) if bytes == [1]));
}

/// The wait before the next try after a failed one, in seconds.
fn waited(tries: &StorageTries, clock: &FixedClock) -> u64 {
    let error = failed();
    let mut next = pin!(tries.next(&error, || None, || ()));
    let mut seconds = 0;
    while now(next.as_mut()).is_none() {
        clock.advance(secs(1));
        seconds += 1;
    }
    seconds
}

#[test]
fn a_fetch_with_no_byte_for_ten_seconds_is_lost() {
    let (tries, clock, _listener) = playing();
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    told.of(0);
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(9));
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(1));
    assert!(matches!(now(read), Some(Err(FetchError::Lost(Lost::Silent)))));
}

#[test]
fn a_slow_fetch_that_brings_bytes_is_not_lost() {
    let (tries, clock, _listener) = playing();
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    told.of(0);
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(9));
    told.of(1);
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(9));
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(1));
    assert!(matches!(now(read), Some(Err(FetchError::Lost(Lost::Silent)))));
}

/// coven tells nothing of a read that waits for a connection that is coming.
#[test]
fn a_read_that_waits_for_a_connection_is_not_lost() {
    let (tries, clock, _listener) = playing();
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(3600));
    assert!(now(read.as_mut()).is_none());
    tries.changes.send_modify(|changes| changes.network += 1);
    assert!(now(read.as_mut()).is_none());

    told.of(0);
    assert!(now(read.as_mut()).is_none(), "the change came before the fetch");
    clock.advance(secs(10));
    assert!(matches!(now(read), Some(Err(FetchError::Lost(Lost::Silent)))));
}

/// A read that brings nothing for ten seconds isn't one the cache serves, so
/// the person sees that the track waits on storage.
#[test]
fn a_long_wait_for_a_connection_shows_as_a_wait_on_storage() {
    const BUFFER: u64 = 1;
    let (tries, clock, fetches) = playing();
    fetches.set_foreground(vec![BUFFER], "track-1");
    let told = fetches.subscribe();
    let shows = || told.waiting().is_some_and(|wait| wait.is_for_a_fetch());
    let progress = fetches.read(BUFFER, tries.stream_fetched());
    let mut read = pin!(tries.unless_lost(hangs(), &progress));

    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(9));
    assert!(now(read.as_mut()).is_none());
    assert!(!shows(), "the cache may still serve the read");
    clock.advance(secs(1));
    assert!(now(read.as_mut()).is_none(), "the read isn't lost");
    assert!(shows());
}

/// coven reads ahead by itself once a read ended and tells nothing of it, so
/// the next read can wait behind a read-ahead that hangs, also when the cache
/// served all the reads before.
#[test]
fn a_read_after_one_that_ended_is_lost_in_silence() {
    let (tries, clock, _listener) = playing();
    bring_bytes(&tries);
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(9));
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(1));
    assert!(matches!(now(read), Some(Err(FetchError::Lost(Lost::Silent)))));
}

/// coven runs the reads of a stream one after another, so one that waits
/// behind a slow one isn't lost while that one brings bytes.
#[test]
fn a_read_behind_a_slow_one_is_not_lost_while_bytes_come() {
    let (tries, clock, _listener) = playing();
    let (slow, waits) = (Told::nothing(), Told::nothing());
    let mut slow_read = pin!(tries.unless_lost(hangs(), &slow.progress));
    let mut waiting_read = pin!(tries.unless_lost(hangs(), &waits.progress));
    for bytes in 0..5 {
        slow.of(bytes);
        assert!(now(slow_read.as_mut()).is_none());
        assert!(now(waiting_read.as_mut()).is_none());
        clock.advance(secs(9));
        assert!(now(slow_read.as_mut()).is_none());
        assert!(now(waiting_read.as_mut()).is_none());
    }
    clock.advance(secs(1));
    assert!(matches!(now(waiting_read), Some(Err(FetchError::Lost(Lost::Silent)))));
}

#[test]
fn a_change_of_network_loses_the_fetch_that_runs() {
    let (tries, _clock, _listener) = playing();
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    told.of(0);
    assert!(now(read.as_mut()).is_none());
    tries.changes.send_modify(|changes| changes.network += 1);
    assert!(matches!(now(read), Some(Err(FetchError::Lost(Lost::NetworkChanged)))));
}

#[test]
fn play_starts_a_try_in_place_of_one_that_brought_nothing() {
    let (tries, clock, listener) = playing();
    assert_eq!(waited(&tries, &clock), 1);
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    assert!(now(read.as_mut()).is_none());
    listener.set_listened(false);
    listener.set_listened(true);
    assert!(matches!(now(read), Some(Err(FetchError::Lost(Lost::PlayPressed)))));
}

#[test]
fn play_leaves_a_read_alone_when_none_was_lost() {
    let (tries, _clock, listener) = playing();
    let told = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &told.progress));

    told.of(0);
    assert!(now(read.as_mut()).is_none());
    listener.set_listened(false);
    listener.set_listened(true);
    assert!(now(read).is_none());
}

#[test]
fn the_waits_between_failed_tries_grow_to_five_seconds() {
    let (tries, clock, _listener) = playing();
    let waits: Vec<u64> = std::iter::repeat_with(|| waited(&tries, &clock)).take(7).collect();
    assert_eq!(waits, [1, 2, 3, 4, 5, 5, 5]);
}

#[test]
fn bytes_start_the_waits_over() {
    let (tries, clock, _listener) = playing();
    assert_eq!(waited(&tries, &clock), 1);
    assert_eq!(waited(&tries, &clock), 2);
    bring_bytes(&tries);
    assert_eq!(waited(&tries, &clock), 1);
}

#[test]
fn a_silent_read_is_asked_again_at_once() {
    let (tries, _clock, _listener) = playing();
    assert!(now(pin!(tries.next(&Lost::Silent, || None, || ()))).is_some());
}

#[test]
fn the_way_back_to_storage_ends_the_wait() {
    let (tries, _clock, _listener) = playing();
    let error = failed();
    let mut next = pin!(tries.next(&error, || None, || ()));

    assert!(now(next.as_mut()).is_none());
    tries.changes.send_modify(|changes| changes.returns += 1);
    assert!(now(next).is_some());
}

/// The way came back once, so one try follows at once, and the next waits.
#[test]
fn a_way_that_came_back_during_a_failing_try_brings_one_try_at_once() {
    let (tries, clock, _listener) = playing();
    tries.changes.send_modify(|changes| changes.returns += 1);
    assert_eq!(waited(&tries, &clock), 0);
    assert_eq!(waited(&tries, &clock), 2);
}

#[test]
fn a_pause_ends_the_tries_until_play() {
    let (tries, clock, listener) = playing();
    let error = failed();
    let mut next = pin!(tries.next(&error, || None, || ()));

    assert!(now(next.as_mut()).is_none());
    listener.set_listened(false);
    assert!(now(next.as_mut()).is_none());
    clock.advance(secs(3600));
    assert!(now(next.as_mut()).is_none());
    listener.set_listened(true);
    assert!(now(next).is_some());
}

#[test]
fn play_ends_the_wait_between_two_tries() {
    let (tries, _clock, listener) = playing();
    let error = failed();
    let mut next = pin!(tries.next(&error, || None, || ()));

    assert!(now(next.as_mut()).is_none());
    listener.set_listened(false);
    listener.set_listened(true);
    assert!(now(next).is_some());
}

/// The person needs storage as the file begins to wait for it and as they press
/// Play, and not at each try between: coven's own waits time those.
#[test]
fn a_file_that_waits_says_once_that_storage_is_needed_and_again_at_play() {
    let (tries, clock, listener) = playing();
    let needed = std::cell::Cell::new(0);
    let error = failed();
    let needs = || needed.set(needed.get() + 1);
    for _ in 0..2 {
        let mut next = pin!(tries.next(&error, || None, needs));
        assert!(now(next.as_mut()).is_none());
        clock.advance(secs(3600));
        assert!(now(next).is_some());
    }
    assert_eq!(needed.get(), 1);

    let mut next = pin!(tries.next(&error, || None, needs));
    assert!(now(next.as_mut()).is_none());
    listener.set_listened(false);
    listener.set_listened(true);
    assert!(now(next).is_some());
    assert_eq!(needed.get(), 2);
    assert!(now(pin!(tries.next(&Lost::PlayPressed, || None, needs))).is_some());
    assert_eq!(needed.get(), 3);
}

/// A chunk of a buffer, as its fill lands them.
const CHUNK: usize = 64 * 1024;

/// A buffer over two chunks that has the first, as a fill that reads ahead of
/// its client leaves it.
fn half_here() -> SharedSparseBuffer {
    let buffer = create_sparse_buffer(2 * CHUNK as u64);
    buffer.append_at(0, &[1; CHUNK]);
    buffer
}

/// Start a client's read of `buffer`'s second chunk, and return once it waits.
fn wait_for_the_rest(buffer: &SharedSparseBuffer) -> std::thread::JoinHandle<()> {
    let mut reader = buffer.new_reader();
    let reading = bae_util::test_spawn::thread(move || {
        assert!(reader.seek(CHUNK as u64));
        let _stopped = reader.read(&mut [0; 8]);
    });
    buffer.wait_until_parked(1);
    reading
}

#[test]
fn a_client_gives_up_after_thirty_seconds_of_waiting() {
    let (tries, clock) = client(true);
    let buffer = half_here();
    let mut gives_up = pin!(tries.client_gives_up(buffer.subscribe_waits()));
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(3600));
    assert!(now(gives_up.as_mut()).is_none(), "the client still reads what is here");

    let reading = wait_for_the_rest(&buffer);
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(29));
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(1));
    assert!(now(gives_up).is_some());
    buffer.cancel();
    reading.join().unwrap();
}

/// The bytes that reach the client end its wait.
#[test]
fn a_client_that_gets_bytes_does_not_give_up() {
    let (tries, clock) = client(true);
    let buffer = half_here();
    let mut gives_up = pin!(tries.client_gives_up(buffer.subscribe_waits()));
    let reading = wait_for_the_rest(&buffer);
    assert!(now(gives_up.as_mut()).is_none());

    clock.advance(secs(29));
    buffer.append_at(CHUNK as u64, &[1; CHUNK]);
    reading.join().unwrap();
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(3600));
    assert!(now(gives_up).is_none());
}

/// Storage's bytes start a client's thirty seconds over before the window they
/// belong to is whole, and a new try that brings none doesn't.
#[test]
fn a_client_does_not_give_up_while_storage_brings_bytes() {
    let (tries, clock) = client(true);
    let buffer = half_here();
    let mut gives_up = pin!(tries.client_gives_up(buffer.subscribe_waits()));
    let reading = wait_for_the_rest(&buffer);
    let told = Told::nothing();
    {
        let mut read = pin!(tries.unless_lost(hangs(), &told.progress));
        for bytes in 0..12 {
            told.of(bytes);
            assert!(now(read.as_mut()).is_none());
            assert!(now(gives_up.as_mut()).is_none());
            clock.advance(secs(9));
        }
    }

    // The last byte came nine seconds ago.
    tries.begin_stream(true);
    let next = Told::nothing();
    let mut read = pin!(tries.unless_lost(hangs(), &next.progress));
    next.of(0);
    assert!(now(read.as_mut()).is_none());
    clock.advance(secs(20));
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(1));
    assert!(now(gives_up).is_some());
    buffer.cancel();
    reading.join().unwrap();
}

/// This device's disk brings the bytes or fails, however slow it is.
#[test]
fn a_client_waits_for_a_file_on_this_device() {
    let (tries, clock) = client(false);
    let buffer = half_here();
    let mut gives_up = pin!(tries.client_gives_up(buffer.subscribe_waits()));
    let reading = wait_for_the_rest(&buffer);
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(3600));
    assert!(now(gives_up).is_none());
    buffer.cancel();
    reading.join().unwrap();
}

/// Playback counts its own silence.
#[test]
fn playback_does_not_give_up() {
    let (tries, clock, _listener) = playing();
    let buffer = half_here();
    let mut gives_up = pin!(tries.client_gives_up(buffer.subscribe_waits()));
    let reading = wait_for_the_rest(&buffer);
    assert!(now(gives_up.as_mut()).is_none());
    clock.advance(secs(3600));
    assert!(now(gives_up).is_none());
    buffer.cancel();
    reading.join().unwrap();
}

/// How the way to storage changed when it went from the first of each pair to
/// the second.
#[test]
fn each_change_of_the_way_counts_as_what_it_is() {
    let way = |network_usable, network_metered, offline| WayToStorage {
        network_usable,
        network_metered,
        offline,
    };
    let counted = |before, now| {
        let mut changes = WayChanges::default();
        changes.count(before, now);
        (changes.network, changes.returns)
    };
    let home = way(Some(true), false, false);
    assert_eq!(counted(home, home), (0, 0));
    assert_eq!(counted(home, way(Some(true), true, false)), (1, 0), "cellular");
    assert_eq!(counted(home, way(Some(false), false, false)), (1, 0), "no network");
    assert_eq!(counted(way(Some(false), false, false), home), (1, 1), "a network again");
    assert_eq!(counted(home, way(Some(true), false, true)), (0, 0), "a pass without an answer");
    assert_eq!(counted(way(Some(true), false, true), home), (0, 1), "a pass with one");
}

/// Which failures another try can mend, a test for each.
macro_rules! failures {
    ($($name:ident: $error:expr => $mends:expr;)*) => {$(
        #[test]
        fn $name() {
            assert_eq!(mends(&DbError::from($error)), $mends);
        }
    )*};
}

fn from_storage(failure: StorageFailure) -> coven::FileReadError {
    coven::FileReadError::Storage(coven::StorageError::from(failure))
}

failures! {
    a_failed_connection_is_tried_again: from_storage(StorageFailure::Network) => true;
    a_damaged_copy_is_tried_again: from_storage(StorageFailure::Corrupted) => true;
    a_provider_that_limits_requests_stops: from_storage(StorageFailure::RateLimited) => false;
    a_full_account_stops: from_storage(StorageFailure::QuotaExceeded) => false;
    a_refused_sign_in_stops: from_storage(StorageFailure::Authentication) => false;
    a_refused_permission_stops: from_storage(StorageFailure::PermissionDenied) => false;
    an_absent_object_stops: from_storage(StorageFailure::NotFound) => false;
    an_absent_bucket_stops: from_storage(StorageFailure::ContainerNotFound) => false;
    no_storage_stops: coven::FileReadError::NoStorage => false;
    a_failed_integrity_check_stops:
        coven::FileReadError::Integrity { id: "file-1".to_string(), cause: None } => false;
    a_missing_original_stops: coven::FileReadError::UserFileMissing {
        id: "file-1".to_string(),
        path: "track.flac".into(),
    } => false;
    a_failed_database_stops: coven::FileReadError::Database(coven::DbError::RollbackFailed) => false;
    a_closed_store_stops: coven::FileReadError::Database(coven::DbError::StoreClosed) => false;
}
