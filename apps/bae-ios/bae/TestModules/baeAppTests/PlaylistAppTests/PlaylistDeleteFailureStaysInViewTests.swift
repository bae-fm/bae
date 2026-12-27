import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person scrolls Night Drive's page past its header, opens Delete
/// playlist… from Playlist options in the bar and taps Delete, and core
/// refuses the delete. The error and its Retry show under the bar, in view,
/// and stay where they are as the list scrolls, and every view the window
/// counts does no more SwiftUI work than its budget from the tap until the
/// app has settled.
///
/// Spec, §5.3 *Playlists*: Delete asks, deletes and returns to Playlists.
final class PlaylistDeleteFailureStaysInViewTests: HostedTestCase {
    @MainActor
    func testRetryShowsUnderTheBarAfterAScroll() async throws {
        let playlists = FakePlaylistState.household()
        playlists.refuse(
            .delete,
            with: BridgeError.Diagnostic(
                category: .database,
                detail: "The playlist cannot be deleted."
            )
        )
        let library = FakeLibrary(playlists: playlists)
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.nightDriveId,
            over: library,
            for: self
        )
        try await screen.scroll(240)
        try await screen.settledTap(.button("Playlist options"))
        try await screen.settledTap(.button("Delete playlist…"))
        let delete = try await screen.element(.button("Delete"))
        try await screen.checkWork(.reportPlaylistDeleteFailure) {
            try await screen.activate(delete)
        }
        let options = try await screen.element(.button("Playlist options"))
        let shown = try await screen.element(.button("Retry")).frame
        XCTAssertGreaterThanOrEqual(shown.minY, options.frame.maxY)
        XCTAssertTrue(screen.window.bounds.contains(shown))
        try await screen.scroll(120)
        let scrolled = try await screen.element(.button("Retry")).frame
        XCTAssertEqual(scrolled, shown)
        XCTAssertEqual(
            library.calls(startingWith: "deletePlaylist"),
            [RecordedCall("deletePlaylist", FakePlaylistState.nightDriveId)]
        )
    }
}
