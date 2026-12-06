/// Which seconds a seek bar's clocks read, so a view computes and renders a
/// clock's text only when the clock can have changed, not on every display
/// frame. A clock floors, ceils or counts down in whole seconds, and its
/// position is clamped to the track's length; the seconds of the position and
/// of what is left, and the length, between them change whenever any clock's
/// text does. Two positions with equal `ClockSeconds` read the same clocks.
public struct ClockSeconds: Equatable {
    private let elapsed: Int64
    private let remaining: Int64?
    private let durationMs: UInt64?

    public init(positionMs: Int64, durationMs: UInt64?) {
        elapsed = Self.floorSeconds(positionMs)
        remaining = durationMs.map {
            Self.floorSeconds(Int64(clamping: $0) - positionMs)
        }
        self.durationMs = durationMs
    }

    /// Whole seconds, rounded toward minus infinity.
    private static func floorSeconds(_ ms: Int64) -> Int64 {
        let seconds = ms / 1000
        return ms % 1000 < 0 ? seconds - 1 : seconds
    }
}
