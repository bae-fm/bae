import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// View ▸ Go to Now Playing shows the playing track's row in its album's
/// open detail: here the grid is scrolled to its end, away from the playing
/// album, and the track is near the end of a long album.
@MainActor
@Suite("Go to Now Playing")
struct GoToNowPlayingTests {
    @Test("Go to Now Playing scrolls to the track's row far down its album")
    func goToNowPlayingScrollsToTheTracksRowFarDown() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.withKeyFocus {
                var playing: String?
                try await run.settled(
                    "the bar to name the playing track; the window's buttons: \(run.buttonNames())"
                ) {
                    playing = try run.playingTitle()
                    return playing != nil
                }
                let track = try #require(playing)
                try await run.scroll(to: .end)
                #expect(try !run.gridShows(track))

                try run.key(.l, modifiers: .command)
                try await run.settled(
                    "the playing track's row to be scrolled into view"
                ) {
                    try run.gridShows(track)
                }
            }
        }
    }
}
