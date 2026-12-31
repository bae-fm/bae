//! Playback whose connection to storage breaks while a track plays: what it
//! plays, shows and asks storage for, until storage is back and after.

use crate::test_playback_behavior::fixtures::*;
use crate::test_playback_behavior::remote_sparse_buffer::RemoteAlbum;
use crate::test_playback_behavior::support::*;
use bae_playback::{PlaybackDiagnostic, PlaybackErrorReason};
use coven::{BodyFailure, Clock, Faults, FixedClock, MemoryRequest, StorageFailure};
use tokio::sync::oneshot;

/// A byte in the first track's second fetch window: storage answers the
/// first window, and half a minute of audio, before a break here.
const IN_SECOND_WINDOW: u64 = MULTI_WINDOW_FETCH + 100_000;

/// A byte in what coven reads ahead by itself once the fill has read two
/// windows one after the other.
const IN_READ_AHEAD: u64 = 2 * MULTI_WINDOW_FETCH + 100_000;

/// Where to play on from so that the audio of the first window, sixteen
/// seconds, runs out ([`Session::play_dry`]).
const NEAR_FIRST_WINDOWS_END: Duration = Duration::from_secs(11);

/// The same for the first two windows, which hold 32 seconds.
const NEAR_SECOND_WINDOWS_END: Duration = Duration::from_secs(27);

const MINUTE: Duration = Duration::from_secs(60);

/// Playback of a stored album whose storage, network and clocks the test
/// drives.
struct OutagePlayback {
    album: RemoteAlbum,
    session: Session,
}

/// One run of the playback service over the album.
struct Session {
    handle: bae_playback::PlaybackHandle,
    progress_rx: bae_playback::PlaybackProgressFeed,
    audio_clock: AudioClock,
    /// Times how the reader asks storage again.
    tries: Arc<FixedClock>,
    /// Times playback's own waits.
    clock: Arc<FixedClock>,
    _capture_rx: bae_playback::test_capture::CaptureStreamRx,
}

impl Session {
    async fn start(library: &TestLibrary) -> Self {
        let now = coven::Clock::now(&coven::SystemClock);
        let tries = Arc::new(FixedClock::new(now));
        let clock = Arc::new(FixedClock::new(now));
        let (device, capture_rx, audio_clock) = bae_playback::test_capture::manual_capture_device();
        let handle = library
            .start_playback_trying_on(
                tries.clone(),
                device,
                Arc::new(bae_playback::WallPlaybackClock::new(clock.clone())),
                MULTI_WINDOW_FETCH,
            )
            .await;
        let progress_rx = handle.subscribe_progress();
        Self { handle, progress_rx, audio_clock, tries, clock, _capture_rx: capture_rx }
    }

    /// Wait for the state that `accept` takes.
    async fn state(&mut self, what: &str, accept: impl Fn(&PlaybackState) -> bool) {
        wait_for_state_on(&mut self.progress_rx, accept)
            .await
            .unwrap_or_else(|| panic!("playback never shows {what}"));
    }

    async fn plays(&mut self, track: &str) {
        self.state("the track playing", |state| {
            matches!(state, PlaybackState::Playing { track: shown, .. } if shown.track_id == track)
        })
        .await;
    }

    /// Wait until `track` plays, moving the tries' clock past each wait that
    /// begins until it does.
    async fn plays_after_tries(&mut self, track: &str) {
        let tries = self.tries.clone();
        let moves = async {
            let mut seen = 0;
            loop {
                seen = tries.sleep_begun_after(seen).await.0;
                tries.advance(Duration::from_secs(5));
            }
        };
        tokio::select! {
            () = self.plays(track) => {}
            () = moves => {}
        }
    }

    async fn is_paused(&mut self, track: &str) {
        self.state("the track paused", |state| {
            matches!(state, PlaybackState::Paused { track: shown, .. } if shown.track_id == track)
        })
        .await;
    }

    /// Play the last seconds of the audio that is here of `track`, from
    /// `from`, until it runs out while the track waits on storage, and return
    /// where it stopped, in ms. Playing starts there with four seconds
    /// decoded and less than that left to decode, so a track that loads again
    /// has no audio left that could start it, however far behind the test the
    /// decoder is.
    async fn play_dry(&mut self, track: &str, from: Duration) -> i64 {
        self.handle.seek(TrackTime::from_duration(from));
        wait_for_seeked_on(&mut self.progress_rx).await.expect("the seek lands");
        self.plays(track).await;
        self.handle.commands_handled().await;
        self.audio_clock.play_dry().await;
        let mut last = None;
        bae_util::test_channels::next_matching(&mut self.progress_rx, HANG_GUARD, |event| {
            match event {
                PlaybackProgress::PositionUpdate { position_ms, .. } => {
                    last = Some(position_ms);
                    None
                }
                PlaybackProgress::StateChanged {
                    state: PlaybackState::Loading { track: LoadingTrack::Prepared(shown), .. },
                } if shown.track_id == track => Some(()),
                PlaybackProgress::PlaybackError { reason } => {
                    panic!("playback stopped on {reason:?}")
                }
                _ => None,
            }
        })
        .await
        .expect("the track loads once its audio has run out");
        last.expect("the track played before its audio ran out")
    }

    /// Wait until the reader waits `wait` before it asks storage again, or,
    /// with ten seconds, until it waits on a fetch.
    async fn tries_wait(&self, wait: Duration) {
        armed(&self.tries, wait).await;
    }

    /// The next position as the device plays, in ms.
    async fn next_position(&mut self) -> i64 {
        next_position(&self.handle, &self.audio_clock, &mut self.progress_rx)
            .await
            .expect("the track plays on")
    }

    /// Wait until this device has every byte of `track`.
    async fn holds_whole(&self, track: &str) {
        wait_for_whole_track(&mut self.handle.follow_track_buffered(), track).await;
    }

    async fn settled(&mut self) -> Vec<PlaybackProgress> {
        settled_events_on(&self.handle, &mut self.progress_rx).await
    }
}

/// Wait until the latest wait that `clock` was asked for ends `wait` from now.
async fn armed(clock: &FixedClock, wait: Duration) {
    tokio::time::timeout(HANG_GUARD, async {
        let mut seen = 0;
        loop {
            let (begun, ends) = clock.sleep_begun_after(seen).await;
            if ends == clock.elapsed() + wait {
                return;
            }
            seen = begun;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("nothing waits {wait:?}"));
}

impl OutagePlayback {
    async fn new() -> Self {
        Self::of(AlbumShape::OneFile).await
    }

    async fn of(shape: AlbumShape) -> Self {
        let album = RemoteAlbum::of(shape).await;
        let session = Session::start(&album.library).await;
        Self { album, session }
    }

    fn track(&self, index: usize) -> String {
        self.album.track_ids[index].clone()
    }

    async fn play(&self, track: &str) {
        self.album.library.play_track(&self.session.handle, track).await;
    }

    /// Fail each read of the album's FLAC `file` with `failure`, until
    /// [`Self::storage_is_back`].
    async fn fail_reads(&self, file: usize, failure: StorageFailure) {
        self.album
            .cloud
            .set_faults(Faults {
                read_failures: [(self.album.flac_objects[file].clone(), failure)].into(),
                ..Faults::none()
            })
            .await;
    }

    async fn storage_is_back(&self) {
        self.album.cloud.set_faults(Faults::none()).await;
    }

    /// Play `track`, the first of the FLAC `file`, up to a read that stops at
    /// byte `at`; the read goes on when the sender returned sends.
    async fn play_up_to(&mut self, track: &str, file: usize, at: u64) -> oneshot::Sender<()> {
        let (reached, observed) = oneshot::channel();
        let (resume, resumed) = oneshot::channel();
        let object = self.album.flac_objects[file].clone();
        self.album.cloud.hold_body_at(object, at, reached, resumed).await;
        self.play(track).await;
        tokio::time::timeout(HANG_GUARD, observed)
            .await
            .expect("playback reads that far")
            .expect("the read reaches the byte");
        self.session.plays(track).await;
        resume
    }

    /// Play `track`, the first of the FLAC `file`, whose reads fail with
    /// `failure` once storage has answered the window that `IN_SECOND_WINDOW`
    /// is in.
    async fn play_into_failing_reads(&mut self, track: &str, file: usize, failure: StorageFailure) {
        let resume = self.play_up_to(track, file, IN_SECOND_WINDOW).await;
        self.fail_reads(file, failure).await;
        resume.send(()).expect("the held read waits");
    }

    /// How many times storage was asked for the FLAC `file`.
    fn asked_for(&self, file: usize) -> usize {
        let object = &self.album.flac_objects[file];
        let requests = self.album.cloud.request_trace();
        requests
            .iter()
            .filter(|request| matches!(request, MemoryRequest::Read(path, _) if *path == *object))
            .count()
    }
}

impl PlaybackFixture for OutagePlayback {
    async fn close(self) {
        self.session.handle.shutdown().await;
        self.album.library.manager().close().await.expect("close the test library");
    }
}

/// A break that ends while audio is buffered shows nothing: the track plays
/// on, and reaches the audio past the break.
#[tokio::test(flavor = "multi_thread")]
async fn a_cut_that_ends_before_the_audio_runs_out_shows_nothing() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let resume = playback.play_up_to(&track, 0, IN_SECOND_WINDOW).await;
        let object = playback.album.flac_objects[0].clone();
        playback
            .album
            .cloud
            .set_faults(Faults {
                body_failures: [(object, BodyFailure::Interrupted(1_000))].into(),
                ..Faults::none()
            })
            .await;
        resume.send(()).expect("the held read waits");
        playback.session.tries_wait(Duration::from_secs(1)).await;

        playback.storage_is_back().await;
        playback.session.tries.advance(Duration::from_secs(1));
        playback.session.holds_whole(&track).await;
        let mut states = Vec::new();
        let session = &mut playback.session;
        play_until(&session.handle, &session.audio_clock, &mut session.progress_rx, |event| {
            match event {
                PlaybackProgress::PositionUpdate { position_ms, .. } if position_ms > 45_000 => {
                    Some(())
                }
                PlaybackProgress::StateChanged { state } => {
                    states.push(state);
                    None
                }
                PlaybackProgress::PlaybackError { reason } => {
                    panic!("playback stopped on {reason:?}")
                }
                _ => None,
            }
        })
        .await
        .expect("the track plays past the break");
        assert!(
            states.iter().all(|state| matches!(state, PlaybackState::Playing { .. })),
            "{states:?}"
        );
    })
    .await;
}

/// A break that outlasts the buffered audio shows the track loading, waiting
/// on storage, and it plays on from the same place once storage answers.
#[tokio::test(flavor = "multi_thread")]
async fn a_cut_that_outlasts_the_audio_plays_on_from_the_same_place() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        playback.play_into_failing_reads(&track, 0, StorageFailure::Network).await;
        let stopped = playback.session.play_dry(&track, NEAR_SECOND_WINDOWS_END).await;
        playback.session.tries_wait(Duration::from_secs(1)).await;

        playback.storage_is_back().await;
        playback.session.tries.advance(Duration::from_secs(1));
        playback.session.plays(&track).await;
        let position = playback.session.next_position().await;
        assert!(
            (stopped..stopped + 1_000).contains(&position),
            "the track stopped at {stopped} ms and went on at {position} ms"
        );
    })
    .await;
}

/// A fetch that storage never answers is lost after ten seconds, and the one
/// that follows it brings the bytes.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_that_never_answers_is_asked_again() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let _hangs = playback.play_up_to(&track, 0, IN_SECOND_WINDOW).await;
        playback.session.play_dry(&track, NEAR_FIRST_WINDOWS_END).await;

        playback.session.tries_wait(Duration::from_secs(10)).await;
        playback.session.tries.advance(Duration::from_secs(10));
        playback.session.plays(&track).await;
        playback.session.holds_whole(&track).await;
    })
    .await;
}

/// coven's own read-ahead that hangs doesn't keep the new try waiting behind
/// it.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_ahead_that_never_answers_ends_with_the_lost_fetch() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let _hangs = playback.play_up_to(&track, 0, IN_READ_AHEAD).await;
        playback.session.play_dry(&track, NEAR_SECOND_WINDOWS_END).await;

        playback.session.tries_wait(Duration::from_secs(10)).await;
        playback.session.tries.advance(Duration::from_secs(10));
        playback.session.plays(&track).await;
        playback.session.holds_whole(&track).await;
    })
    .await;
}

/// A read-ahead can be a stream's first request to storage, when the cache has
/// the file's start.
#[tokio::test(flavor = "multi_thread")]
async fn a_read_ahead_past_the_cached_start_ends_with_the_lost_fetch() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let _left = playback.play_up_to(&track, 0, IN_READ_AHEAD).await;
        playback.session.handle.stop();
        playback
            .session
            .state("playback stopped", |state| matches!(state, PlaybackState::Stopped))
            .await;

        let _hangs = playback.play_up_to(&track, 0, IN_READ_AHEAD).await;
        playback.session.play_dry(&track, NEAR_SECOND_WINDOWS_END).await;
        playback.session.tries_wait(Duration::from_secs(10)).await;
        playback.session.tries.advance(Duration::from_secs(10));
        playback.session.plays(&track).await;
        playback.session.holds_whole(&track).await;
    })
    .await;
}

/// A move to another network loses the fetch that runs over the old one, and
/// the next goes out at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_change_of_network_asks_again_at_once() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let _hangs = playback.play_up_to(&track, 0, IN_SECOND_WINDOW).await;
        playback.session.tries_wait(Duration::from_secs(10)).await;

        playback.album.installation.join_network(true);
        playback.session.holds_whole(&track).await;
    })
    .await;
}

/// Play into an outage that lasts a minute past the audio, and return where
/// the track stopped, in ms.
async fn play_until_storage_is_given_up(playback: &mut OutagePlayback, track: &str) -> i64 {
    playback.play_into_failing_reads(track, 0, StorageFailure::Network).await;
    let stopped = playback.session.play_dry(track, NEAR_SECOND_WINDOWS_END).await;
    armed(&playback.session.clock, MINUTE).await;
    playback.session.clock.advance(MINUTE);
    playback.session.is_paused(track).await;
    let reason = bae_util::test_channels::next_matching(
        &mut playback.session.progress_rx,
        HANG_GUARD,
        |event| match event {
            PlaybackProgress::StaysPaused { reason } => Some(reason),
            _ => None,
        },
    )
    .await
    .expect("the person reads why the track paused");
    assert!(
        matches!(
            reason,
            PlaybackErrorReason::Diagnostic { failure: PlaybackDiagnostic::Network, .. }
        ),
        "{reason:?}"
    );
    stopped
}

/// A minute without audio pauses the track where it stopped, and Play goes on
/// from there.
#[tokio::test(flavor = "multi_thread")]
async fn a_minute_of_silence_pauses_the_track_and_play_goes_on_from_there() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let stopped = play_until_storage_is_given_up(playback, &track).await;

        playback.storage_is_back().await;
        playback.session.handle.resume();
        playback.session.plays(&track).await;
        let position = playback.session.next_position().await;
        assert!(
            (stopped..stopped + 1_000).contains(&position),
            "the track paused at {stopped} ms and went on at {position} ms"
        );
    })
    .await;
}

/// Play while storage is still out of reach counts a new minute.
#[tokio::test(flavor = "multi_thread")]
async fn play_during_the_outage_counts_a_new_minute() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        play_until_storage_is_given_up(playback, &track).await;

        // What the decoder still made of the bytes that are here after the
        // device found no audio plays first.
        let session = &playback.session;
        session.handle.resume();
        session.handle.commands_handled().await;
        let plays_the_rest = async {
            session.audio_clock.play_dry().await;
            std::future::pending::<()>().await;
        };
        tokio::select! {
            () = armed(&session.clock, MINUTE) => {}
            () = plays_the_rest => {}
        }
        playback.session.clock.advance(MINUTE);
        playback.session.is_paused(&track).await;
    })
    .await;
}

/// The place that the outage paused the track at stays over a restart.
#[tokio::test(flavor = "multi_thread")]
async fn a_restart_keeps_the_place_the_outage_paused_at() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        let stopped = play_until_storage_is_given_up(playback, &track).await;
        playback.session.handle.shutdown().await;

        playback.session = Session::start(&playback.album.library).await;
        playback.session.is_paused(&track).await;
        let events = playback.session.settled().await;
        assert!(
            !events.iter().any(|event| matches!(
                event,
                PlaybackProgress::PlaybackError { .. } | PlaybackProgress::StaysPaused { .. }
            )),
            "a track loaded paused shows no failure: {events:?}"
        );

        playback.storage_is_back().await;
        playback.session.handle.resume();
        playback.session.plays(&track).await;
        let position = playback.session.next_position().await;
        assert!(
            (stopped - 1_000..stopped + 1_000).contains(&position),
            "the track paused at {stopped} ms and went on at {position} ms"
        );
    })
    .await;
}

/// A failure that another try can't mend stops the track at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_refused_sign_in_stops_the_track() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        playback.play_into_failing_reads(&track, 0, StorageFailure::Authentication).await;
        bae_util::test_channels::next_matching(
            &mut playback.session.progress_rx,
            HANG_GUARD,
            |event| matches!(event, PlaybackProgress::PlaybackError { .. }).then_some(()),
        )
        .await
        .expect("the track stops with the reason");
    })
    .await;
}

/// A failure that another try can't mend, before the first audio came, stops
/// the load, and the track never shows as playing.
#[tokio::test(flavor = "multi_thread")]
async fn a_refused_sign_in_stops_a_load() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        playback.fail_reads(0, StorageFailure::Authentication).await;
        playback.play(&track).await;

        let session = &mut playback.session;
        let states = collect_states_on(&mut session.progress_rx, |state| {
            matches!(state, PlaybackState::Stopped)
        })
        .await;
        assert!(matches!(states.last(), Some(PlaybackState::Stopped)), "{states:?}");
        assert!(
            !states.iter().any(|state| matches!(state, PlaybackState::Playing { .. })),
            "{states:?}"
        );
        let events = session.settled().await;
        let after = states_in(&events);
        assert!(
            after.iter().all(|state| matches!(state, PlaybackState::Stopped)),
            "playback stays stopped: {after:?}"
        );
    })
    .await;
}

/// A pause ends the tries while audio is buffered, and Play asks at once.
#[tokio::test(flavor = "multi_thread")]
async fn a_pause_ends_the_tries_and_play_asks_at_once() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        playback.play_into_failing_reads(&track, 0, StorageFailure::Network).await;
        playback.session.tries_wait(Duration::from_secs(1)).await;

        playback.session.handle.pause();
        playback.session.is_paused(&track).await;
        playback.session.settled().await;
        let asked = playback.asked_for(0);
        playback.session.tries.advance(60 * MINUTE);
        playback.session.clock.advance(60 * MINUTE);
        let events = playback.session.settled().await;
        assert!(states_in(&events).is_empty(), "a pause shows nothing more: {events:?}");
        assert_eq!(playback.asked_for(0), asked, "a pause asks storage for nothing");

        playback.storage_is_back().await;
        playback.session.handle.resume();
        playback.session.plays(&track).await;
        playback.session.holds_whole(&track).await;
    })
    .await;
}

/// A pause after the audio ran out ends the minute's count, and Play goes on
/// from the same place.
#[tokio::test(flavor = "multi_thread")]
async fn a_pause_after_the_audio_ran_out_ends_the_count() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        playback.play_into_failing_reads(&track, 0, StorageFailure::Network).await;
        let stopped = playback.session.play_dry(&track, NEAR_SECOND_WINDOWS_END).await;

        playback.session.handle.pause();
        playback.session.is_paused(&track).await;
        playback.session.clock.advance(60 * MINUTE);
        let events = playback.session.settled().await;
        assert!(
            !events.iter().any(|event| matches!(event, PlaybackProgress::StaysPaused { .. })),
            "a paused track counts no silence: {events:?}"
        );

        playback.storage_is_back().await;
        playback.session.handle.resume();
        playback.session.plays(&track).await;
        let position = playback.session.next_position().await;
        assert!(
            (stopped..stopped + 1_000).contains(&position),
            "the track paused at {stopped} ms and went on at {position} ms"
        );
    })
    .await;
}

/// A seek while a fetch hangs plays from the new place.
#[tokio::test(flavor = "multi_thread")]
async fn a_seek_during_the_tries_plays_from_the_new_place() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let track = playback.track(0);
        playback.play_into_failing_reads(&track, 0, StorageFailure::Network).await;
        playback.session.play_dry(&track, NEAR_SECOND_WINDOWS_END).await;
        playback.session.tries_wait(Duration::from_secs(1)).await;

        playback.session.handle.seek(TrackTime::from_duration(Duration::from_secs(50)));
        playback.storage_is_back().await;
        playback.session.plays_after_tries(&track).await;
        let position = playback.session.next_position().await;
        assert!((49_000..52_000).contains(&position), "the track went on at {position} ms");
    })
    .await;
}

/// A skip to a track whose file storage serves plays it, and storage is asked
/// no more for the one left.
#[tokio::test(flavor = "multi_thread")]
async fn a_skip_during_the_tries_ends_them() {
    with_fixture(OutagePlayback::of(AlbumShape::FilePerTrack), async |playback| {
        let [first, last] = [playback.track(0), playback.track(2)];
        playback.play_into_failing_reads(&first, 0, StorageFailure::Network).await;
        playback.session.play_dry(&first, NEAR_SECOND_WINDOWS_END).await;

        playback.play(&last).await;
        playback.session.plays(&last).await;
        playback.session.holds_whole(&last).await;
        let asked = playback.asked_for(0);
        playback.session.tries.advance(MINUTE);
        playback.session.settled().await;
        assert_eq!(playback.asked_for(0), asked, "the track left is asked for no more");
    })
    .await;
}

/// The track that plays ends while the next one's file is still out of reach:
/// the next one is current, waits on storage and counts its own minute, and
/// plays once storage answers.
#[tokio::test(flavor = "multi_thread")]
async fn the_next_track_waits_on_storage_once_it_is_current() {
    with_fixture(OutagePlayback::of(AlbumShape::FilePerTrack), async |playback| {
        let [second, third] = [playback.track(1), playback.track(2)];
        playback.fail_reads(2, StorageFailure::Network).await;
        playback.play(&second).await;
        playback.session.plays(&second).await;
        playback.session.holds_whole(&second).await;

        play_to_track_end(&playback.session.handle, &playback.session.audio_clock).await;
        playback
            .session
            .state("the next track loading", |state| {
                matches!(
                    state,
                    PlaybackState::Loading { track: LoadingTrack::Prepared(shown), .. }
                        if shown.track_id == third
                )
            })
            .await;
        armed(&playback.session.clock, MINUTE).await;

        playback.storage_is_back().await;
        playback.session.plays_after_tries(&third).await;
    })
    .await;
}

/// A stream of the album's FLAC as a receiver or a Subsonic client reads it,
/// whose tries `tries` times, and the bytes the file has.
async fn client_stream(
    album: &RemoteAlbum,
    tries: &Arc<FixedClock>,
) -> (bae_audio::sparse_buffer::SharedSparseBuffer, u64) {
    let library = &album.library;
    let audio = library.records().track_audio(&album.track_ids[0]).await.expect("the track");
    let store = library.store().under_clock_for_test(tries.clone());
    let streams = bae_track_audio::TrackStreams::new(
        Arc::new(bae_records::Records::new(store, library.ids().clone())),
        library.files().clone(),
        library.diagnostics().clone(),
    );
    let segment = &audio.segments[0];
    let stream = streams.open_release_file_stream(segment.file, segment.file_size).await;
    (stream, segment.file_size)
}

/// Read `stream` to its end on a thread of its own, as a response does, while
/// `meanwhile` runs: how many bytes came, and why the stream stopped when it
/// did.
async fn read_to_end(
    album: &RemoteAlbum,
    stream: &bae_audio::sparse_buffer::SharedSparseBuffer,
    meanwhile: impl std::future::Future<Output = ()>,
) -> (u64, Option<String>) {
    let mut reader = stream.new_reader();
    let reading = album.library.diagnostics().blocking("read a client's stream", move || {
        let mut chunk = vec![0; 64 * 1024];
        let mut read = 0;
        loop {
            match reader.read(&mut chunk) {
                Ok(0) => return (read, None),
                Ok(bytes) => read += bytes as u64,
                Err(stop) => return (read, Some(format!("{stop:?}"))),
            }
        }
    });
    let both = async { tokio::join!(reading, meanwhile) };
    let (read, ()) = tokio::time::timeout(HANG_GUARD, both).await.expect("the stream ends");
    read.expect("the read ends")
}

/// A client's stream whose connection breaks goes on once storage is back.
#[tokio::test(flavor = "multi_thread")]
async fn a_clients_stream_goes_on_after_a_cut() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let tries = playback.session.tries.clone();
        playback.fail_reads(0, StorageFailure::Network).await;
        let (stream, size) = client_stream(&playback.album, &tries).await;
        let read = read_to_end(&playback.album, &stream, async {
            playback.session.tries_wait(Duration::from_secs(1)).await;
            playback.storage_is_back().await;
            tries.advance(Duration::from_secs(1));
        });
        assert_eq!(read.await, (size, None));
    })
    .await;
}

/// A client whose stream gets no byte for thirty seconds gets its end.
#[tokio::test(flavor = "multi_thread")]
async fn a_clients_stream_ends_after_thirty_seconds_with_no_byte() {
    with_fixture(OutagePlayback::new(), async |playback| {
        let tries = playback.session.tries.clone();
        playback.fail_reads(0, StorageFailure::Network).await;
        let (stream, _) = client_stream(&playback.album, &tries).await;
        let read = read_to_end(&playback.album, &stream, async {
            playback.session.tries_wait(Duration::from_secs(1)).await;
            tries.advance(Duration::from_secs(30));
        });
        let (read, stopped) = read.await;
        assert_eq!(read, 0);
        let stopped = stopped.expect("the stream ends with a reason");
        assert!(stopped.contains("StorageUnreachable"), "{stopped}");
    })
    .await;
}
