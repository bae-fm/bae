//! The device that plays to no speaker: it pulls at real time and discards the
//! samples. The playback CPU probe measures through it, and the phones' build
//! on a desktop host (`bae_phone`), which the Android app's tests load, and the
//! GPUI app's real-library tests play on it, since a build machine may have no
//! sound device.
//!
//! In the phones' build it pulls no more of a track once the track has played
//! [`PHONE_HOST_STOPS_AT`], so no track ends on its own and what an app test
//! reads never depends on how long the test took to get there.

use crate::audio_output::{
    AudioDrain, AudioError, AudioEventSender, AudioOutput, AudioOutputControls, AudioOutputDevice,
    AudioStream, DrainStatus, SourceLock,
};
use crate::source::PlaybackSource;
use crate::StreamPosition;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

/// Where the phones' build stops pulling a track: past half of a test
/// library's one-second tracks, which counts a play (spec §5.3), and short of
/// their end.
const PHONE_HOST_STOPS_AT: StreamPosition = StreamPosition::from_millis(750);

/// A device every output of which paces to real time and discards its samples.
pub struct SilentAudioDevice;

impl AudioOutputDevice for SilentAudioDevice {
    fn open_output(&self) -> Result<Box<dyn AudioOutput>, AudioError> {
        Ok(Box::new(SilentOutput))
    }
}

/// Runs the same per-buffer work the cpal sink does (`pull_samples`, the
/// replay-gain and volume multiply, position ticks, completion), and paces
/// itself by sleeping one buffer's wall-clock duration after each pull in place
/// of a device's clock. The pacing makes the decoder fill and then park as it
/// does on a device, so what playback reports, and the CPU it takes, are those
/// of real playback.
struct SilentOutput;

impl AudioOutput for SilentOutput {
    fn create_stream(
        &mut self,
        controls: AudioOutputControls,
        source: Arc<Mutex<PlaybackSource>>,
        source_sample_rate: u32,
        source_channels: u32,
        audio_events: AudioEventSender,
        position_update_interval_ms: u32,
    ) -> Result<Box<dyn AudioStream>, AudioError> {
        let channels = source_channels.max(1);
        // 1024 frames a buffer: the pacing's granularity, not the total work.
        Ok(Box::new(DrainThread::spawn(
            controls,
            source,
            audio_events,
            position_update_interval_ms,
            1024 * channels as usize,
            true,
            cfg!(bae_phone).then_some(PHONE_HOST_STOPS_AT),
            move |samples| {
                let frames = (samples.len() / channels as usize) as u64;
                std::thread::sleep(bae_util::sample_time::frame_start(frames, source_sample_rate));
            },
        )))
    }
}

/// An output's stream with no device behind it: a thread draining the source
/// into `on_samples` until the stream is dropped. Persistent, like a device's:
/// a paused, starved or drained source idles the thread, which waits on the
/// player's controls until something could give it work.
pub(crate) struct DrainThread {
    stop: Arc<AtomicBool>,
    controls: AudioOutputControls,
    thread: Option<std::thread::JoinHandle<()>>,
}

impl DrainThread {
    /// A stream draining `source` by `controls` as fast as `on_samples`
    /// returns and the source fills. With `stops_at`, it pulls no more of a
    /// track once the track has played that far, and waits for another.
    #[expect(clippy::too_many_arguments, reason = "each is one setting of the drain thread")]
    pub(crate) fn spawn(
        controls: AudioOutputControls,
        source: Arc<Mutex<PlaybackSource>>,
        audio_events: AudioEventSender,
        position_update_interval_ms: u32,
        buf_len: usize,
        apply_gain: bool,
        stops_at: Option<StreamPosition>,
        mut on_samples: impl FnMut(&[f32]) + Send + 'static,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let mut drain = AudioDrain::new(
            controls.clone(),
            source.clone(),
            audio_events,
            position_update_interval_ms,
        );
        let thread_controls = controls.clone();
        let running = stop.clone();
        #[expect(
            clippy::disallowed_methods,
            reason = "test support with no Diagnostics: the stream joins its thread when dropped"
        )]
        let thread = std::thread::spawn(move || {
            let mut buf = vec![0.0f32; buf_len];
            loop {
                // Read before the stop flag and the drain, so a stop or new
                // work that lands after this read ends the wait at once.
                let seen = thread_controls.drain_changes();
                if running.load(Ordering::Acquire) {
                    break;
                }
                let stopped_short = stops_at.is_some_and(|at| {
                    source.lock().unwrap_or_else(PoisonError::into_inner).position() >= at
                });
                if stopped_short {
                    thread_controls.wait_for_drain_work(seen);
                    continue;
                }
                match drain.drain_iteration(&mut buf, apply_gain, SourceLock::Wait) {
                    DrainStatus::Idle => thread_controls.wait_for_drain_work(seen),
                    DrainStatus::Samples { read, .. } => on_samples(&buf[..read]),
                }
            }
        });
        Self { stop, controls, thread: Some(thread) }
    }
}

impl AudioStream for DrainThread {
    fn play(&self) -> Result<(), AudioError> {
        Ok(()) // The thread is already running from `spawn`.
    }
}

impl Drop for DrainThread {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Release);
        self.controls.wake_drain();
        if let Some(handle) = self.thread.take() {
            if let Err(e) = handle.join() {
                tracing::warn!("audio drain thread panicked during shutdown: {:?}", e);
            }
        }
    }
}

#[cfg(test)]
#[path = "silent_output_tests.rs"]
mod tests;
