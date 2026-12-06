/// Which seconds a seek bar's clocks read, so a view computes and renders a
/// clock's text only when the clock can have changed, not on every display
/// frame. A clock floors, ceils or counts down in whole seconds, and its
/// position is clamped to the track's length; the seconds of the position and
/// of what is left, and the length, between them change whenever any clock's
/// text does. Two positions with equal `ClockSeconds` read the same clocks,
/// which `ClockSecondsTests` checks against core's clocks: it fails when a
/// change to how core rounds a clock breaks that.
public struct ClockSeconds: Hashable {
    /// What is known of the track's length: it, and the seconds left.
    private struct Length: Hashable {
        let durationMs: UInt64
        let remaining: Int64
    }

    private let elapsed: Int64
    /// `nil` while the track's length is unknown.
    private let length: Length?

    public init(positionMs: Int64, durationMs: UInt64?) {
        elapsed = Self.floorSeconds(positionMs)
        length = durationMs.map {
            Length(
                durationMs: $0,
                remaining: Self.floorSeconds(Int64(clamping: $0) - positionMs)
            )
        }
    }

    /// Whole seconds, rounded toward minus infinity.
    private static func floorSeconds(_ ms: Int64) -> Int64 {
        let seconds = ms / 1000
        return ms % 1000 < 0 ? seconds - 1 : seconds
    }
}
