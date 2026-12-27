import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person opens Delete playlist… from Playlist options and taps Delete in
/// its question, in a window of the running app. Core deletes the playlist,
/// the Playlists screen shows again without it, and every view the window
/// counts does no more SwiftUI work than its budget from the tap until the
/// app has settled.
///
/// Spec, §5.3 *Playlists*: Delete asks, deletes and returns to Playlists.
final class PlaylistDeleteReturnsToPlaylistsTests: HostedTestCase {
    @MainActor
    func testThePlaylistIsNoLongerListed() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        try await screen.settledTap(.button(starting: "Playlist To Edit"))
        try await screen.settledTap(.button("Playlist options"))
        try await screen.settledTap(.button("Delete playlist…"))
        _ = try await screen.element(.text("Delete Playlist To Edit?"))
        let delete = try await screen.element(.button("Delete"))
        let over = try await screen.counting("deleting the playlist") {
            try await screen.activate(delete)
            try await screen.untilSettled("the Playlists screen to show again") {
                library.calls(startingWith: "deletePlaylist").count == 1
            }
            return WorkBudgets.overBudget(.deletePlaylist, counter: screen.work)
        }
        _ = try await screen.element(.button(starting: "Night Drive"))
        try await screen.gone(.button(starting: "Playlist To Edit"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "deletePlaylist"),
            [RecordedCall("deletePlaylist", FakePlaylistState.toEditId)]
        )
    }
}
