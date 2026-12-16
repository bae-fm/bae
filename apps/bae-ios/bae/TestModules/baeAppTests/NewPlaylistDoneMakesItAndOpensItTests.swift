import FakeCore
import XCTest

@testable import baeAppTestSupport
@testable import ShotsHarness

/// The person types a name into the New playlist sheet and taps Done, in a
/// window of the running app. Core makes the playlist, its page opens with
/// the name, and every view the window counts does no more SwiftUI work than
/// its budget from the tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: Done makes the playlist and opens its page.
final class NewPlaylistDoneMakesItAndOpensItTests: XCTestCase {
    @MainActor
    func testItsPageShowsTheName() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        try await screen.settledTap(.button("New playlist"))
        try await screen.replaceText(in: .field("Name"), with: "Made Playlist")
        try await screen.untilSettled("Done to turn on") {
            screen.find(.button("Done"))?.isEnabled == true
        }
        screen.window.endEditing(true)
        try await screen.untilSettled("the playlist form to finish editing")
        let done = try await screen.element(.button("Done"))
        let over = try await screen.performing(
            .makePlaylist,
            settling: "the playlist's page to open",
            until: { library.line.calls.all.contains { $0.name == "playlistHead.setId" } }
        ) {
            try await screen.activate(done)
            try await Wait.until {
                !library.calls(startingWith: "createPlaylistOfPicked").isEmpty
            }
        }
        _ = try await screen.element(.button("Playlist options"))
        _ = try await screen.element(.text("Made Playlist"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "createPlaylist"),
            [RecordedCall("createPlaylistOfPicked", "Made Playlist, private, []")]
        )
    }
}
