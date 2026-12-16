import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person opens Edit playlist… from Playlist options, changes the name and
/// taps Done, in a window of the running app. Core renames the playlist, the
/// page shows the new name, and every view the window counts does no more
/// SwiftUI work than its budget from the tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: Edit playlist… renames the playlist.
final class PlaylistEditRenamesItTests: XCTestCase {
    @MainActor
    func testThePageShowsTheNewName() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.toEditId,
            over: library,
            for: self
        )
        try await screen.settledTap(.button("Playlist options"))
        try await screen.settledTap(.button("Edit playlist…"))
        try await screen.replaceTextWithoutFocus(in: .field("Name"), with: "Long Road")
        let done = try await screen.element(.button("Done"))
        let over = try await screen.counting("renaming the playlist") {
            try await screen.activate(done)
            try await screen.untilSettled("the page to show the new name") {
                library.calls(startingWith: "editPlaylist").count == 1
            }
            return WorkBudgets.overBudget(.renamePlaylist, counter: screen.work)
        }
        _ = try await screen.element(.text("Long Road"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "editPlaylist"),
            [RecordedCall("editPlaylist", "\(FakePlaylistState.toEditId), Long Road, private")]
        )
    }
}
