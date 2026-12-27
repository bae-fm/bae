import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person types a name into the New playlist sheet and taps Done, in a
/// window of the running app. Core makes the playlist, its page opens with
/// the name, and every view the window counts does no more SwiftUI work than
/// its budget from the tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: Done makes the playlist and opens its page. The
/// sheet can't be cancelled while the playlist saves.
final class NewPlaylistDoneMakesItAndOpensItTests: HostedTestCase {
    @MainActor
    func testItsPageShowsTheName() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        XCTAssertNil(screen.find(.button(starting: "Made Playlist")))
        let create = "createPlaylistOfPicked"
        library.line.hold(call: create)
        try await screen.settledTap(.button("New playlist"))
        XCTAssertFalse(screen.hasFocusedTextField)
        try await screen.replaceText(in: .field("Name"), with: "Made Playlist")
        XCTAssertTrue(screen.hasFocusedTextField)
        try await screen.untilSettled("Done to turn on") {
            screen.find(.button("Done"))?.isEnabled == true
        }
        let done = try await screen.element(.button("Done"))
        let over = try await screen.performing(
            .makePlaylist,
            settling: "the playlist's page to open",
            until: { library.line.calls.all.contains { $0.name == "playlistHead.setId" } }
        ) {
            try await screen.activate(done)
            try await screen.untilSettled("the playlist write to reach core") {
                library.calls(startingWith: create).count == 1
            }
            XCTAssertFalse(screen.hasFocusedTextField)
            XCTAssertEqual(screen.find(.button("Cancel"))?.isEnabled, false)
            XCTAssertEqual(screen.find(.button("Done"))?.isEnabled, false)
            XCTAssertTrue(library.line.handOnHeld(call: create))
        }
        XCTAssertNil(screen.find(.field("Name")))
        _ = try await screen.element(.button("Playlist options"))
        _ = try await screen.element(.text("Made Playlist"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.calls(startingWith: "createPlaylist"),
            [RecordedCall("createPlaylistOfPicked", "Made Playlist, private, []")]
        )
    }
}
