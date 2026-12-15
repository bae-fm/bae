//! The seek bar's clocks: what its labels read of a position, and when they
//! next read something else.

use bae_bridge_shared::BridgeDurationClock;
use bae_util::duration::SeekBarClocks;

/// The clocks of a seek bar that shows elapsed and remaining time together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgePositionClocks {
    pub elapsed: BridgeDurationClock,
    /// A track of unknown length has no countdown to its end.
    pub remaining: Option<BridgeDurationClock>,
}

mirror_struct! {
    BridgePositionClocks = bae_util::duration::PositionClocks,
    from_core: fn,
    fields: { elapsed, remaining },
}

#[uniffi::export]
pub fn bridge_elapsed_and_remaining(
    position_ms: i64,
    duration_ms: Option<u64>,
) -> BridgePositionClocks {
    BridgePositionClocks::from_core(SeekBarClocks::elapsed_and_remaining(position_ms, duration_ms))
}

/// The two clocks a seek bar shows. Mirror of bae-util's `SeekBarClocks`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeSeekBarClocks {
    /// Pregap countdown before track start; elapsed or remaining afterward,
    /// per `show_remaining_time`.
    pub leading: BridgeDurationClock,
    /// The track's total length; `None` when it is not known.
    pub trailing: Option<BridgeDurationClock>,
}

mirror_struct! {
    BridgeSeekBarClocks = bae_util::duration::SeekBarClocks,
    from_core: fn,
    fields: { leading, trailing },
}

/// Which clocks a view shows of a playing position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeClockFaces {
    /// The time played.
    Elapsed,
    /// The time left, or the time played while the length is unknown.
    Remaining,
    /// The time played and the time left, side by side.
    ElapsedAndRemaining,
}

mirror_enum! {
    BridgeClockFaces = bae_util::duration::ClockFaces,
    into_core: fn,
    variants: { Elapsed, Remaining, ElapsedAndRemaining },
}

/// The first position after `position_ms` at which one of the clocks in
/// `faces` reads another second; `None` once none of them changes again.
#[uniffi::export]
pub fn bridge_next_clock_change(
    position_ms: i64,
    duration_ms: Option<u64>,
    faces: BridgeClockFaces,
) -> Option<i64> {
    faces.into_core().next_change_ms(position_ms, duration_ms)
}

/// The seek bar's two labels, for a position within a track.
///
/// Named apart from the record it returns: uniffi-bindgen-cs would otherwise emit
/// a C# method whose name is the type's, and Windows has no compiler here.
///
/// `show_remaining` is the user's `show_remaining_time` config, which the UI
/// reads off the config mirror and never stores itself. The pregap countdown
/// overrides it while `position_ms` is negative. A `duration_ms` of `None` is a
/// track whose length is unknown: no total, and no end countdown.
#[uniffi::export]
pub fn bridge_seek_bar(
    position_ms: i64,
    duration_ms: Option<u64>,
    show_remaining: bool,
) -> BridgeSeekBarClocks {
    BridgeSeekBarClocks::from_core(bae_util::duration::SeekBarClocks::new(
        position_ms,
        duration_ms,
        show_remaining,
    ))
}

#[cfg(test)]
#[test]
fn two_position_clocks_count_the_pregap_and_leave_an_unknown_end_blank() {
    let clocks = bridge_elapsed_and_remaining(-1_200, None);
    assert!(clocks.elapsed.negative);
    assert_eq!(clocks.elapsed.seconds, 2);
    assert_eq!(clocks.remaining, None);
    assert_eq!(bridge_elapsed_and_remaining(-1_200, Some(60_000)).remaining, Some(clocks.elapsed));
    assert_eq!(
        bridge_elapsed_and_remaining(1_000, Some(60_000)).remaining,
        Some(bae_util::duration::DurationClock::remaining(1_000, 60_000))
    );
}
