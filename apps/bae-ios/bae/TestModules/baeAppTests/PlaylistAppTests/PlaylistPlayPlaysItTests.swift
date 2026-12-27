import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps Play on a playlist's page, in a window of the running app.
/// The app asks core to play the playlist in its order, and every view the
/// window counts does no more SwiftUI work than its budget from the tap until
/// the app has settled.
///
/// Spec, §5.3 *Playlists*: Play plays the playlist from its first entry.
final class PlaylistPlayPlaysItTests: HostedTestCase {
    @MainActor
    func testCoreIsAskedToPlayItInOrder() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
            over: library,
            for: self
        )
        let play = try await screen.element(.button("Play"))
        let over = try await screen.counting("playing the playlist") {
            try await screen.activate(play)
            try await screen.untilSettled("core to be asked to play") {
                library.calls(startingWith: "playPlaylist").count == 1
            }
            return WorkBudgets.overBudget(.playPlaylist, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "playPlaylist"),
            [RecordedCall("playPlaylist", "\(FakePlaylistState.nightDriveId), none, false")]
        )
    }
}
