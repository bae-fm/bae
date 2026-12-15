use super::*;

/// A level measured at `lufs` with a peak low enough that the clip cap never
/// binds.
fn level(lufs: f64) -> Option<(f64, f64)> {
    Some((lufs, 0.1))
}

fn db(gain: f32) -> f64 {
    20.0 * f64::from(gain).log10()
}

#[test]
fn off_plays_every_track_unchanged() {
    let loudness = TrackLoudness::new(level(-24.0), level(-12.0));
    assert_eq!(loudness.gain_linear(ReplayGainMode::Off), 1.0);
}

#[test]
fn per_track_brings_the_tracks_own_loudness_to_the_target() {
    let loudness = TrackLoudness::new(level(-24.0), level(-12.0));
    assert!((db(loudness.gain_linear(ReplayGainMode::Track)) - 6.0).abs() < 1e-4);
}

#[test]
fn per_album_brings_the_albums_loudness_to_the_target() {
    let loudness = TrackLoudness::new(level(-24.0), level(-12.0));
    assert!((db(loudness.gain_linear(ReplayGainMode::Album)) + 6.0).abs() < 1e-4);
}

#[test]
fn a_boost_is_capped_so_the_peak_cannot_clip() {
    let loudness = TrackLoudness::new(Some((-30.0, 0.5)), None);
    assert_eq!(loudness.gain_linear(ReplayGainMode::Track), 2.0);
}

#[test]
fn the_other_measurement_stands_in_for_a_missing_one() {
    let album_only = TrackLoudness::new(None, level(-12.0));
    assert!((db(album_only.gain_linear(ReplayGainMode::Track)) + 6.0).abs() < 1e-4);
    let track_only = TrackLoudness::new(level(-24.0), None);
    assert!((db(track_only.gain_linear(ReplayGainMode::Album)) - 6.0).abs() < 1e-4);
}

#[test]
fn a_track_with_no_loudness_plays_unchanged_under_every_setting() {
    let loudness = TrackLoudness::new(None, None);
    for mode in [ReplayGainMode::Off, ReplayGainMode::Track, ReplayGainMode::Album] {
        assert_eq!(loudness.gain_linear(mode), 1.0, "{mode:?}");
    }
}

#[test]
fn the_shared_setting_gives_each_value_it_is_set_to() {
    let mode = ReplayGainModeCell::new(ReplayGainMode::Off);
    let loudness = TrackLoudness::new(level(-24.0), level(-12.0));
    assert_eq!(loudness.gain_linear(mode.get()), 1.0);

    mode.set(ReplayGainMode::Track);
    assert!((db(loudness.gain_linear(mode.get())) - 6.0).abs() < 1e-4);

    mode.set(ReplayGainMode::Album);
    assert!((db(loudness.gain_linear(mode.get())) + 6.0).abs() < 1e-4);
}
