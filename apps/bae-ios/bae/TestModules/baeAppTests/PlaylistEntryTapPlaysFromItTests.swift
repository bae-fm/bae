import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps an entry on a playlist's page, in a window of the running
/// app. The app asks core to play the playlist from that entry, and every
/// view the window counts does no more SwiftUI work than its budget from the
/// tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: a tap on an entry plays the playlist from it.
final class PlaylistEntryTapPlaysFromItTests: HostedTestCase {
    @MainActor
    func testCoreIsAskedToPlayFromTheEntry() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
            over: library,
            for: self
        )
        let entry = try await screen.element(.button(starting: "Second Floor"))
        let over = try await screen.counting("playing from the entry") {
            try await screen.activate(entry)
            try await screen.untilSettled("core to be asked to play") {
                library.calls(startingWith: "playPlaylist").count == 1
            }
            return WorkBudgets.overBudget(.playFromEntry, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "playPlaylist"),
            [
                RecordedCall(
                    "playPlaylist",
                    "\(FakePlaylistState.nightDriveId), \(FakePlaylistState.nightDriveId)-second-floor, false"
                )
            ]
        )
    }
}
