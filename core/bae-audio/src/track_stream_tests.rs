use super::*;

#[test]
fn test_push_pull_samples() {
    let (mut sink, mut source, _ready) = create_track_stream_pair(44100, 2);

    let samples = vec![0.1, 0.2, 0.3, 0.4];
    let pushed = sink.push_samples(&samples);
    assert_eq!(pushed, 4);

    let mut output = vec![0.0; 4];
    let pulled = source.pull_samples(&mut output);
    assert_eq!(pulled, 4);
    assert_eq!(output, samples);
}

#[test]
fn test_finished_flag() {
    let (mut sink, source, _ready) = create_track_stream_pair(44100, 2);

    assert!(!source.is_finished());
    assert!(!source.producer_finished());

    sink.mark_finished();

    assert!(source.producer_finished());
    assert!(source.is_finished()); // Empty buffer + finished = done
}

#[test]
fn test_position_tracking() {
    let (mut sink, mut source, _ready) = create_track_stream_pair_with_capacity(44100, 2, 10000);

    // 1000 stereo samples = 500 frames.
    let samples: Vec<f32> = (0..1000).map(|i| i as f32 * 0.001).collect();
    sink.push_samples(&samples);

    let mut output = vec![0.0; 1000];
    source.pull_samples(&mut output);

    // Position counts frames, not samples.
    assert_eq!(source.state.position_samples(), 500);

    // 500 / 44100 ≈ 11.3ms
    let pos = source.position();
    assert!(pos.as_millis() >= 11 && pos.as_millis() <= 12);
}

#[test]
fn test_cancel() {
    let (sink, source, _ready) = create_track_stream_pair(44100, 2);

    assert!(!sink.is_cancelled());
    assert!(!source.is_cancelled());

    source.cancel();

    assert!(sink.is_cancelled());
    assert!(source.is_cancelled());
}

#[test]
fn test_buffer_full() {
    let (mut sink, _source, _ready) = create_track_stream_pair_with_capacity(44100, 2, 10);

    // Pushing past capacity pushes only what fits.
    let samples = vec![0.5; 20];
    let pushed = sink.push_samples(&samples);

    assert!(pushed <= 10);
}

#[test]
fn test_buffer_empty() {
    let (_sink, mut source, _ready) = create_track_stream_pair(44100, 2);

    let mut output = vec![0.0; 10];
    let pulled = source.pull_samples(&mut output);

    assert_eq!(pulled, 0);
}

/// Ready fires when the ring is full, not before: 99 samples of a 100-sample
/// ring leave it unfired, the 100th fires it.
#[test]
fn test_ready_signal_fires_when_the_ring_is_full() {
    let (mut sink, _source, mut ready_rx) = create_track_stream_pair_with_capacity(44100, 2, 100);

    let samples: Vec<f32> = (0..100).map(|i| i as f32 * 0.01).collect();
    sink.push_samples_blocking(&samples[..99]);
    assert!(
        matches!(ready_rx.told.try_recv(), Err(oneshot::error::TryRecvError::Empty)),
        "Ready signal should not fire before the ring is full"
    );
    sink.push_samples_blocking(&samples[99..]);
    assert!(ready_rx.told.try_recv().is_ok(), "Ready signal should fire once the ring is full");
}

/// A track starts with a lead of seconds of audio decoded: the ring a stream
/// pair makes holds enough that the decoder crosses into a file's next window
/// before the track is ready, not after.
#[test]
fn a_stream_pair_holds_seconds_of_lead() {
    let (mut sink, _source, mut ready_rx) = create_track_stream_pair(44100, 2);

    // A tenth of a second of audio is far from a lead.
    sink.push_samples_blocking(&vec![0.0; 44100 * 2 / 10]);
    assert!(
        matches!(ready_rx.told.try_recv(), Err(oneshot::error::TryRecvError::Empty)),
        "a tenth of a second is not ready"
    );
    // Two seconds still is not.
    sink.push_samples_blocking(&vec![0.0; 44100 * 2 * 19 / 10]);
    assert!(
        matches!(ready_rx.told.try_recv(), Err(oneshot::error::TryRecvError::Empty)),
        "two seconds is not ready"
    );
}

/// A ring that ran dry is ready again once it is full, and the wait for that
/// starts from the dry ring.
#[test]
fn a_dry_ring_is_ready_again_once_it_is_full() {
    let (mut sink, mut source, _ready) = create_track_stream_pair_with_capacity(44100, 1, 100);
    assert_eq!(sink.push_samples_blocking(&[0.1; 100]), 100);
    assert!(!source.is_dry());
    assert_eq!(source.pull_samples(&mut [0.0; 100]), 100);
    assert!(source.is_dry());

    let mut ready = source.when_ready();
    sink.push_samples_blocking(&[0.1; 60]);
    assert!(
        matches!(ready.told.try_recv(), Err(oneshot::error::TryRecvError::Empty)),
        "a ring that is part full is not ready"
    );
    sink.push_samples_blocking(&[0.1; 40]);
    assert!(ready.told.try_recv().is_ok(), "the full ring is ready");
}

/// A wait for a ring that is full already, or whose track has finished,
/// resolves at once: the producer has nothing left to tell.
#[test]
fn a_wait_for_a_full_ring_resolves_at_once() {
    let (mut sink, source, _ready) = create_track_stream_pair_with_capacity(44100, 1, 100);
    sink.push_samples_blocking(&[0.1; 100]);
    assert!(source.when_ready().told.try_recv().is_ok());
}

#[test]
fn a_wait_for_a_finished_track_resolves_at_once() {
    let (mut sink, source, _ready) = create_track_stream_pair_with_capacity(44100, 1, 100);
    sink.push_samples_blocking(&[0.1; 10]);
    sink.mark_finished();
    assert!(source.when_ready().told.try_recv().is_ok());
}

/// A track shorter than the threshold is ready once it finishes.
#[test]
fn test_ready_signal_on_finish() {
    // Capacity 1000, which 100 samples never fill.
    let (mut sink, _source, mut ready_rx) = create_track_stream_pair_with_capacity(44100, 2, 1000);

    let samples: Vec<f32> = (0..100).map(|i| i as f32 * 0.001).collect();
    sink.push_samples_blocking(&samples);
    assert!(
        matches!(ready_rx.told.try_recv(), Err(oneshot::error::TryRecvError::Empty)),
        "100 samples never fill the ring"
    );
    sink.mark_finished();
    assert!(ready_rx.told.try_recv().is_ok(), "Ready signal should fire on finish");
}

/// The production producer pushes more samples than the ring holds, so it
/// parks when the ring fills and resumes as a draining consumer frees space.
/// Every sample is delivered in order across the park boundary.
#[test]
fn push_samples_blocking_parks_until_consumer_drains() {
    // Ring capacity (8) is far below the total pushed (40), so the producer
    // must park on full at least once.
    let (mut sink, mut source, _ready) = create_track_stream_pair_with_capacity(44100, 1, 8);
    let total = 40usize;
    let samples: Vec<f32> = (0..total).map(|i| i as f32).collect();
    let expected = samples.clone();

    let consumer = bae_util::test_spawn::thread(move || {
        let mut got: Vec<f32> = Vec::new();
        while got.len() < total {
            let mut buf = [0.0f32; 4];
            let seen = source.pushes();
            let n = source.pull_samples(&mut buf);
            if n == 0 {
                source.wait_for_push_after(seen);
                continue;
            }
            got.extend_from_slice(&buf[..n]);
        }
        got
    });

    let pushed = sink.push_samples_blocking(&samples);
    assert_eq!(pushed, total, "every sample is eventually pushed");
    assert_eq!(
        consumer.join().unwrap(),
        expected,
        "samples arrive in order across the park boundary"
    );
}

/// A blocked producer (ring full, no consumer draining) returns from
/// `push_samples_blocking` when the stream is cancelled mid-push, having
/// pushed fewer than all its samples.
#[test]
fn push_samples_blocking_returns_on_cancel_mid_push() {
    let (mut sink, source, _ready) = create_track_stream_pair_with_capacity(44100, 1, 8);
    let samples = vec![1.0f32; 100];

    // Nobody drains, so the producer fills the ring and parks; cancel wakes it.
    let canceller = bae_util::test_spawn::thread(move || {
        source.wait_until_producer_parked();
        source.cancel();
    });

    let pushed = sink.push_samples_blocking(&samples);
    canceller.join().unwrap();

    assert!(sink.is_cancelled(), "the stream is cancelled");
    assert!(pushed < samples.len(), "cancel interrupts the blocked push before all samples land");
}

/// Silence frames are pushed as zeroed samples, `channels` per frame.
#[test]
fn push_silence_frames_blocking_pushes_zeroed_frames() {
    let (mut sink, mut source, _ready) = create_track_stream_pair_with_capacity(44100, 2, 10000);

    let pushed = sink.push_silence_frames_blocking(100);
    assert_eq!(pushed, 100, "100 frames pushed");

    let mut out = vec![0.5f32; 200]; // 100 frames * 2 channels
    let n = source.pull_samples(&mut out);
    assert_eq!(n, 200);
    assert!(out[..200].iter().all(|&s| s == 0.0), "silence frames are zeroed");
}

/// A stream with zero channels can't form frames, so silence-frame pushing is
/// a no-op rather than dividing by zero.
#[test]
fn push_silence_frames_blocking_zero_channels_is_noop() {
    let (mut sink, _source, _ready) = create_track_stream_pair_with_capacity(44100, 0, 100);
    assert_eq!(sink.push_silence_frames_blocking(50), 0);
}

/// A producer parked on a full ring returns once the consumer is dropped:
/// nothing can drain the ring any more, and the drop is what wakes it.
#[test]
fn push_samples_blocking_returns_when_the_stream_is_dropped() {
    use std::sync::mpsc;

    let (mut sink, source, _ready) = create_track_stream_pair_with_capacity(44100, 1, 8);
    let (pushed_tx, pushed_rx) = mpsc::channel();
    let producer = bae_util::test_spawn::thread(move || {
        pushed_tx.send(sink.push_samples_blocking(&[1.0f32; 100])).unwrap();
    });

    source.wait_until_producer_parked();
    drop(source);

    let pushed = pushed_rx
        .recv_timeout(bae_util::test_channels::HANG_GUARD)
        .expect("the parked producer never woke after the stream was dropped");
    producer.join().unwrap();
    assert!(pushed < 100, "the push stops with samples left over");
}
