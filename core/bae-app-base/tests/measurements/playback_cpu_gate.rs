//! When the playback CPU measurement (`playback_cpu.rs`) fails: the two
//! ceilings on what steady-state playback may spend.

/// Ceiling on how much CPU steady-state playback may spend per second of audio,
/// as a multiple of what it costs *this machine* to simply decode that same
/// second of audio.
///
/// The numerator (playback) and denominator (a bare decode of the same file,
/// in-process, same build, moments earlier) usually move together with host
/// speed. CPU-frequency scaling can separate them because playback wakes
/// intermittently while the baseline decodes continuously; the absolute limit
/// below distinguishes that measurement effect from expensive playback.
///
/// What it measures is the work playback does *on top of* the decode it cannot
/// avoid: the drain, the gain, the position ticks, the ring-buffer fill. A bare
/// decode is 1x by definition, and healthy playback sits several times above that
/// — most of the ratio is that per-buffer overhead. The regressions this catches
/// are the ones that inflate that dominant term: a spin, a per-buffer allocation,
/// a resampler, a tick fan-out. A spin sends it to 20x+; a doubling of the
/// overhead term roughly doubles the ratio.
///
/// It does *not* sensitively catch a re-decode. Playback already pays one decode,
/// so decoding twice adds only one more decode's worth to a numerator that is
/// already several decodes wide — the ratio moves by about 1, inside the noise.
/// The old absolute ceiling could not catch that either; nothing measuring a
/// fraction-of-a-percent-of-a-core cost over a short window can resolve a delta
/// that small. This guards the multiple-x jump, not a few-percent drift.
///
/// Calibrated, not guessed. Measured on release: idle, CUE/FLAC 2.8–5.1x and MP3
/// 5.1–6.8x. Under CPU contention the numerator's system-time share gets noisy
/// and the readings drift up — the worst across dozens of bursty-load runs was
/// MP3 at ~10.1x, FLAC ~7.6x. That ~2x peak-to-median spread is the real floor on
/// what this can resolve, and it is why the ceiling is loose: 15.0 clears the
/// worst observed reading by ~1.5x, while still identifying the relative half of
/// a 3x-and-up explosion from a spin or an egregious per-buffer regression.
pub(crate) const MAX_DECODE_MULTIPLE: f64 = 15.0;

/// Absolute ceiling on steady-state playback: five percent of one core.
///
/// The relative gate can read high when a host runs the full-speed decode
/// baseline at a higher CPU frequency than the intermittently scheduled
/// real-time playback threads. That is not a playback regression while the
/// measured playback work remains below this ceiling. Conversely, a slow host
/// may cross this absolute ceiling while its decode multiple remains healthy.
/// Playback fails the gate only when it crosses both limits.
pub(crate) const MAX_REALTIME_FACTOR: f64 = 0.05;

pub(crate) fn playback_cpu_exceeds_limits(decode_multiple: f64, realtime_factor: f64) -> bool {
    decode_multiple >= MAX_DECODE_MULTIPLE && realtime_factor >= MAX_REALTIME_FACTOR
}
