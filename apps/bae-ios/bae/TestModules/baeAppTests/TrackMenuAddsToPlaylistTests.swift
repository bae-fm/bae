import FakeCore
import XCTest

@testable import IosServices
@testable import baeAppTestSupport

/// The person opens a track's menu on an album's page, chooses Add to
/// playlist… and taps a playlist's row, in a window of the running app. The
/// app asks core to add the track to the playlist, the sheet closes, and every
/// view the window counts does no more SwiftUI work than its budget from the
/// tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: a track's menu adds the track to a playlist.
final class TrackMenuAddsToPlaylistTests: HostedTestCase {
    @MainActor
    func testCoreIsAskedToAddTheTrackAndTheSheetCloses() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .album(id: FakeAlbumPage.twelveDiscsId),
            showing: .button(containing: "Track 1-01"),
            for: self
        )
        try await screen.openMenu(ofRow: .button(containing: "Track 1-01"))
        try await screen.settledTap(.button("Add to playlist…"))
        let row = try await screen.element(.button(starting: "Night Drive"))
        let over = try await screen.counting("adding the track to the playlist") {
            try await screen.activate(row)
            try await screen.untilSettled("the sheet to close") {
                library.calls(startingWith: "appendTracksToPlaylist").count == 1
            }
            return WorkBudgets.overBudget(.addTrackToPlaylist, counter: screen.work)
        }
        try await screen.gone(.text("Add to playlist"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "appendTracksToPlaylist"),
            [
                RecordedCall(
                    "appendTracksToPlaylist",
                    "\(FakePlaylistState.nightDriveId), [\"twelve-discs-1-1\"]"
                )
            ]
        )
    }
}
