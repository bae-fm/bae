import BaeKit
import Foundation

public struct Track: Identifiable, Equatable, Sendable {
    public let id: String
    public var title: String
    public var durationClock: BridgeDurationClock
    /// The artist to show on the row, or `nil` for none — core's decision (set
    /// only for a compilation).
    public var displayArtist: BridgeCreditLine?
    public var positionText: String
    /// How the track's row shows this person's rating of it.
    public var rating: BridgeTrackRating
    /// What playback does with the track while it is the current track;
    /// `nil` on every other row.
    public var current: BridgeCurrentTrackState?

    public var durationLabel: String { DurationClock.label(durationClock) }

    public init(from bridge: BridgeTrack) {
        id = bridge.id
        title = bridge.title
        durationClock = bridge.durationClock
        displayArtist = bridge.displayArtist
        positionText = bridge.positionText
        rating = bridge.rating
        current = bridge.current
    }
}
