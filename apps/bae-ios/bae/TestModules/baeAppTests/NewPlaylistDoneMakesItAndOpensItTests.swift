import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person types a name into the New playlist sheet and taps Done, in a
/// window of the running app. Core makes the playlist, its page opens with
/// the name.
///
/// Spec, §5.3 *Playlists*: Done makes the playlist and opens its page.
final class NewPlaylistDoneMakesItAndOpensItTests: XCTestCase {
    @MainActor
    func testItsPageShowsTheName() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        try await screen.settledTap(.button("New playlist"))
        try await screen.replaceTextWithoutFocus(in: .field("Name"), with: "Made Playlist")
        try await screen.wait(for: "Done to turn on") {
            screen.find(.button("Done"))?.isEnabled == true
        }
        let done = try await screen.element(.button("Done"))
        // Not counted: Done pushes the page while the sheet closes, and the
        // window's turns and questions of that overlap differ from run to
        // run, which no budget states.
        try await screen.activate(done)
        try await screen.untilSettled("the playlist's page to open") {
            library.line.calls.all.contains { $0.name == "playlistHead.setId" }
        }
        _ = try await screen.element(.button("Playlist options"))
        _ = try await screen.element(.text("Made Playlist"))
        XCTAssertEqual(
            library.calls(startingWith: "createPlaylist"),
            [RecordedCall("createPlaylistOfPicked", "Made Playlist, private, []")]
        )
    }
}
