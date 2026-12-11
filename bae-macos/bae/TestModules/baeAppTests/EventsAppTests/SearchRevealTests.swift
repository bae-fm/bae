import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport

/// A search result picked in the running app shows the album, or the track's
/// row in the album's open detail, wherever the album grid is scrolled: here
/// the album is the oldest, on the grid's last row, and the track is far down
/// its long detail, opened by the pick.
@MainActor
@Suite("Revealing a picked search result")
struct SearchRevealTests {
    /// The oldest album, on the last row of the newest-first grid, and one of
    /// its 60 tracks.
    private static let farAlbum = "Album 00"
    private static let farTrack = "Album 00 Track 50"

    @Test("A picked album far down the grid is scrolled into view")
    func pickedAlbumFarDownTheGridIsScrolledIntoView() async throws {
        try await GridWindow.open(.landscape) { run in
            let recording = run.recording
            #expect(recording.card(Self.farAlbum) == nil)

            try await run.search(for: Self.farAlbum)
            try await run.pickAlbumResult(Self.farAlbum)
            try await Wait.until("the picked album to be scrolled into view") {
                recording.card(Self.farAlbum) != nil
            }
        }
    }

    @Test("A picked track far down the grid is scrolled into view")
    func pickedTrackFarDownTheGridIsScrolledIntoView() async throws {
        try await GridWindow.open(.landscape) { run in
            #expect(try !run.gridShows(Self.farTrack))

            try await run.search(for: Self.farTrack)
            let mark = run.recording.mark()
            try await run.pickTrackResult(Self.farTrack)
            // The grid scrolls the album into view, opens its detail, reads
            // its tracks and scrolls the row into view, then says so.
            try await run.recording.waitFor(.trackRevealed, since: mark)
            #expect(
                try run.gridShows(Self.farTrack),
                "the grid stands at \(String(describing: run.recording.passes().last?.offset))"
            )
        }
    }
}
