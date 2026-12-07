import BaeKit
import Testing

@testable import bae

struct TrackTests {
    @Test("track stores core-rendered position text")
    func storesCoreRenderedPositionText() {
        let track = Track(
            from: BridgeTrack(
                id: "track-1",
                title: "Track Title",
                durationClock: BridgeDurationClock.length(ms: 180_000),
                displayArtist: nil,
                positionText: "A",
                rating: .stars(mine: nil),
            )
        )

        #expect(track.positionText == "A")
    }

    @Test("a track carries the person's stars")
    func carriesStars() {
        let track = Track(
            from: BridgeTrack(
                id: "track-1",
                title: "Track Title",
                durationClock: BridgeDurationClock.length(ms: 180_000),
                displayArtist: nil,
                positionText: "1",
                rating: .stars(mine: .four),
            )
        )

        #expect(track.rating == .stars(mine: .four))
    }
}
