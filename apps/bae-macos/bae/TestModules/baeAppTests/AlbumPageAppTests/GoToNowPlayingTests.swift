import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// Command-L finds the paused track in its album from the far end of the grid.
@MainActor
@Suite("Go to Now Playing")
struct GoToNowPlayingTests {
    @Test("Go to Now Playing scrolls to the track's row far down its album")
    func goToNowPlayingScrollsToTheTracksRowFarDown() async throws {
        try await PlayingFixture.open { run, _ in
            let track = PlayingFixture.pregapTrack
            #expect(try run.isPlaying(track.display.title))
            try await run.scroll(to: .end)
            #expect(try !run.gridShows(track.display.title))
            let request = BridgeAlbumDetailRequest(
                albumId: track.display.albumId,
                chosenReleaseId: track.display.releaseId,
                trackId: track.trackId
            )
            let mark = run.recording.mark()
            let line = try #require(run.fake).line
            let before = line.calls.all.count
            try await run.withKeyFocus {
                try run.key(.l, modifiers: .command)
                try await run.settled("the paused track to scroll into view") {
                    run.recording.has(.trackRevealed, since: mark)
                }
            }
            let calls = line.calls.all.dropFirst(before)
                .filter { $0.name == "albumTrackList.setId" }
            #expect(
                calls == [RecordedCall("albumTrackList.setId", "\(request)")]
            )
            #expect(try run.gridShows(track.display.title))
        }
    }
}
