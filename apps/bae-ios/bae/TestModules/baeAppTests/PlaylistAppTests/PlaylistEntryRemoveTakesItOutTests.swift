import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person opens an entry's menu and chooses Remove from playlist, in a
/// window of the running app. Core takes the entry out, the page no longer
/// lists it, and every view the window counts does no more SwiftUI work than
/// its budget from the choice until the app has settled.
///
/// Spec, §5.3 *Playlists*: an entry's menu offers Remove from playlist.
final class PlaylistEntryRemoveTakesItOutTests: HostedTestCase {
    @MainActor
    func testThePageNoLongerListsTheEntry() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
            over: library,
            for: self
        )
        try await screen.openMenu(ofRow: .button(starting: "Second Floor"))
        let remove = try await screen.element(.button("Remove from playlist"))
        let over = try await screen.counting("removing the entry") {
            try await screen.activate(remove)
            try await screen.untilSettled("the page to drop the entry") {
                library.calls(startingWith: "removePlaylistEntry").count == 1
            }
            return WorkBudgets.overBudget(.removePlaylistEntry, counter: screen.work)
        }
        try await screen.gone(.button(starting: "Second Floor"))
        _ = try await screen.element(.button(starting: "Harbor Lights"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "removePlaylistEntry"),
            [
                RecordedCall(
                    "removePlaylistEntry",
                    "\(FakePlaylistState.nightDriveId), \(FakePlaylistState.nightDriveId)-second-floor"
                )
            ]
        )
    }
}
