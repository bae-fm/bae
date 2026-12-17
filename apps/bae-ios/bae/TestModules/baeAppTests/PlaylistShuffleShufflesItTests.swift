import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person chooses Shuffle in Playlist options, in a window of the running
/// app. The app asks core to play the playlist shuffled, and every view the
/// window counts does no more SwiftUI work than its budget from the choice
/// until the app has settled.
///
/// Spec, §5.3 *Playlists*: Playlist options offers Shuffle.
final class PlaylistShuffleShufflesItTests: HostedTestCase {
    @MainActor
    func testCoreIsAskedToPlayItShuffled() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
            over: library,
            for: self
        )
        try await screen.settledTap(.button("Playlist options"))
        let shuffle = try await screen.element(.button("Shuffle"))
        let over = try await screen.counting("shuffling the playlist") {
            try await screen.activate(shuffle)
            try await screen.untilSettled("core to be asked to play") {
                library.calls(startingWith: "playPlaylist").count == 1
            }
            return WorkBudgets.overBudget(.shufflePlaylist, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "playPlaylist"),
            [RecordedCall("playPlaylist", "\(FakePlaylistState.nightDriveId), none, true")]
        )
    }
}
