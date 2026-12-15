import BaeKit

extension BridgeDurationClock {
    /// The clock core shows for a track `ms` milliseconds long ("3:07"),
    /// for the fixtures that build tracks by hand.
    public static func length(ms: UInt64) -> BridgeDurationClock {
        guard let clock = bridgeClock(ms: Int64(ms)) else {
            preconditionFailure(
                "core labels every length that is not negative"
            )
        }
        return clock
    }
}
