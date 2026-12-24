import BaeKit

/// How far the identifications running right now have got, whoever started
/// them.
public struct IdentificationProgress: Equatable, Sendable {
    /// How many have ended.
    public let identified: UInt32
    /// How many there are.
    public let total: UInt32
    /// The share of them that has ended, zero while nothing is running.
    public let fraction: Double

    public init(identified: UInt32, total: UInt32, fraction: Double) {
        self.identified = identified
        self.total = total
        self.fraction = fraction
    }

    init(bridge: BridgeImportCounts) {
        self.init(
            identified: bridge.identified,
            total: bridge.admitted,
            fraction: bridge.identifiedFraction
        )
    }
}
