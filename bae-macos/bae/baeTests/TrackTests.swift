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
                durationMs: 180_000,
                durationClock: BridgeDurationClock.length(ms: 180_000),
                artistLine: .named("Artist Name"),
                displayArtist: nil,
                positionText: "A",
                works: [],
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
                durationMs: 180_000,
                durationClock: BridgeDurationClock.length(ms: 180_000),
                artistLine: .named("Artist Name"),
                displayArtist: nil,
                positionText: "1",
                works: [],
                rating: .stars(mine: .four),
            )
        )

        #expect(track.rating == .stars(mine: .four))
    }
}
