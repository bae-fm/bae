//! The gain a track plays at, from the loudness it and its release were
//! measured at.

use bae_preferences::ReplayGainMode;
use bae_types::resolved_track_audio::ResolvedTrackAudio;

/// Target playback loudness the replay gain aims each track/album at, in LUFS.
/// -18 LUFS is a common reference for quiet-listening normalization.
const REPLAY_GAIN_TARGET_LUFS: f64 = -18.0;

/// The gain in dB that brings audio measured at `loudness_lufs` to the target
/// loudness, before the peak cap: the value ReplayGain tags carry.
pub fn loudness_gain_db(loudness_lufs: f64) -> f64 {
    REPLAY_GAIN_TARGET_LUFS - loudness_lufs
}

/// The linear gain that brings audio measured at `loudness_lufs` to the
/// target loudness, before the peak cap. `1.0` = no change.
pub(crate) fn loudness_gain_linear(loudness_lufs: f64) -> f64 {
    10f64.powf(loudness_gain_db(loudness_lufs) / 20.0)
}

/// [`loudness_gain_linear`], for a test of another crate that checks the gain
/// playback applies.
#[cfg(any(test, feature = "test-utils"))]
pub fn loudness_gain_linear_for_test(loudness_lufs: f64) -> f64 {
    loudness_gain_linear(loudness_lufs)
}

/// What was measured of one track and of its release: each level's
/// `(loudness in LUFS, true peak, linear)`, or `None` where nothing usable was
/// measured (NULL measurements, or a near-silent track).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackLoudness {
    track: Option<(f64, f64)>,
    album: Option<(f64, f64)>,
}

impl TrackLoudness {
    pub fn new(track: Option<(f64, f64)>, album: Option<(f64, f64)>) -> Self {
        Self { track, album }
    }

    /// A track with no measurements, which plays unchanged under every
    /// setting.
    pub fn unmeasured() -> Self {
        Self::new(None, None)
    }

    /// The measurements stored for `audio`'s track and its release.
    pub fn of(audio: &ResolvedTrackAudio) -> Self {
        Self::new(
            audio.track_loudness_lufs.zip(audio.track_peak_linear),
            audio.album_loudness_lufs.zip(audio.album_peak_linear),
        )
    }

    /// Linear playback gain under `mode`. `1.0` = no change.
    ///
    /// The gain is a view of (stored measurements, mode, target), never stored.
    /// `Off` plays at unity. `Track`/`Album` pick that level's `(loudness,
    /// peak)`, falling back to the other level when the preferred one wasn't
    /// measured, and to unity when neither was. For the chosen level the gain
    /// brings the measured loudness to the target, then is capped at
    /// `1.0/peak` so a boosted track can't clip.
    pub fn gain_linear(&self, mode: ReplayGainMode) -> f32 {
        let chosen = match mode {
            ReplayGainMode::Off => None,
            ReplayGainMode::Track => self.track.or(self.album),
            ReplayGainMode::Album => self.album.or(self.track),
        };

        let Some((loudness_lufs, peak_linear)) = chosen else {
            return 1.0;
        };

        let gain = loudness_gain_linear(loudness_lufs);
        // Cap the gain so the loudest true-peak sample can't exceed full scale.
        // A non-positive peak (no usable peak) imposes no cap.
        let max_safe = if peak_linear > 0.0 { 1.0 / peak_linear } else { f64::INFINITY };
        gain.min(max_safe) as f32
    }
}

/// The device's loudness setting as playback follows it: one value, shared by
/// the handle that sets it and the source that plays, so a change applies to
/// the track already playing and to the one staged after it.
#[derive(Debug, Clone)]
pub struct ReplayGainModeCell(std::sync::Arc<std::sync::atomic::AtomicU8>);

impl ReplayGainModeCell {
    pub fn new(mode: ReplayGainMode) -> Self {
        Self(std::sync::Arc::new(std::sync::atomic::AtomicU8::new(Self::code(mode))))
    }

    pub fn set(&self, mode: ReplayGainMode) {
        self.0.store(Self::code(mode), std::sync::atomic::Ordering::Relaxed);
    }

    pub fn get(&self) -> ReplayGainMode {
        match self.0.load(std::sync::atomic::Ordering::Relaxed) {
            0 => ReplayGainMode::Off,
            1 => ReplayGainMode::Track,
            _ => ReplayGainMode::Album,
        }
    }

    fn code(mode: ReplayGainMode) -> u8 {
        match mode {
            ReplayGainMode::Off => 0,
            ReplayGainMode::Track => 1,
            ReplayGainMode::Album => 2,
        }
    }
}

#[cfg(test)]
#[path = "replay_gain_tests.rs"]
mod tests;
