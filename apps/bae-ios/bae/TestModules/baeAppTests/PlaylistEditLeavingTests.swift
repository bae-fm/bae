import BaeKit
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps Done on the Edit playlist sheet, the sheet closes, and
/// core then refuses the edit: the edit goes on, and its failure shows in an
/// alert.
///
/// Spec, §9, *Across the apps*: closing a sheet does not stop a write the
/// person started there, and a failure that arrives afterwards shows in an
/// alert.
final class PlaylistEditLeavingTests: HostedTestCase {
    @MainActor
    func testClosingTheSheetLeavesTheEditRunning() async throws {
        let refusal = BridgeError.Diagnostic(category: .config, detail: "Test refusal")
        let playlists = FakePlaylistState.household()
        playlists.refuse(.edit, with: refusal)
        let library = FakeLibrary(playlists: playlists)
        let screen = try await HostedScreen.playlistPage(
            FakePlaylistState.toEditId,
            over: library,
            for: self
        )
        try await screen.settledTap(.button("Playlist options"))
        try await screen.settledTap(.button("Edit playlist…"))
        try await screen.replaceText(in: .field("Name"), with: "Long Road")
        library.line.hold(call: "editPlaylist")
        let done = try await screen.element(.button("Done"))
        let over = try await screen.performing(
            .closePlaylistSheetWhileSaving,
            settling: "the failed edit to show"
        ) {
            try await screen.activate(done)
            try await screen.untilSettled("the edit to be asked for") {
                library.calls(startingWith: "editPlaylist").count == 1
            }
            XCTAssertEqual(screen.find(.button("Cancel"))?.isEnabled, false)
            // UIKit closes a sheet on a swipe without running its Cancel
            // button.
            let sheet = try XCTUnwrap(screen.window.presentedControllers.last)
            await withCheckedContinuation { dismissal in
                sheet.dismiss(animated: true) { dismissal.resume() }
            }
            try await screen.untilSettled("the playlist sheet to close")
            XCTAssertTrue(
                library.line.handOnHeld(call: "editPlaylist"),
                "Closing the sheet ended the edit"
            )
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        let line = try XCTUnwrap(DisplayError(refusal)).line
        _ = try await screen.element(.any(containing: "Could not save the playlist: \(line)"))
    }
}
