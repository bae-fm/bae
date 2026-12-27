import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps Cancel on the New playlist sheet, in a window of the
/// running app. The sheet closes, the Playlists screen lists the same
/// playlists, core made none, and every view the window counts does no more
/// SwiftUI work than its budget from the tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: Cancel closes the sheet and makes nothing.
final class NewPlaylistCancelClosesItsSheetTests: HostedTestCase {
    @MainActor
    func testThePlaylistsScreenShowsAgainAndNothingWasMade() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        try await screen.settledTap(.button("New playlist"))
        let cancel = try await screen.element(.button("Cancel"))
        let over = try await screen.counting("cancelling the New playlist sheet") {
            try await screen.activate(cancel)
            try await screen.untilSettled("the sheet to close")
            return WorkBudgets.overBudget(.cancelNewPlaylist, counter: screen.work)
        }
        try await screen.gone(.field("Name"))
        _ = try await screen.element(.button(starting: "Night Drive"))
        XCTAssertNil(screen.find(.button(starting: "Made Playlist")))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(library.calls(startingWith: "createPlaylist"), [])
    }
}
