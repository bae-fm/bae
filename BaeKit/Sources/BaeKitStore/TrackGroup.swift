import BaeKit

public struct TrackGroup: Sendable {
    /// The side or disc that heads the group, when it has a heading.
    public var heading: BridgeSideHeading?
    public var tracks: [Track]
    public var totalDuration: BridgeDurationUnits?
    /// The place among `tracks` of the first one the second column lists, or
    /// `nil` when one column lists them all. Core decides.
    public var secondColumnStart: Int?

    public init(from bridge: BridgeTrackGroup) {
        heading = bridge.heading
        tracks = bridge.tracks.map(Track.init(from:))
        totalDuration = bridge.totalDuration
        secondColumnStart = bridge.secondColumnStart.map(Int.init)
    }
}
