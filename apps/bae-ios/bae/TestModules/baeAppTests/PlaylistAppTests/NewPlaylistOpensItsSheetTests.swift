import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps New playlist on the Playlists screen, in a window of the
/// running app, over a fake core that gives the library its playlists. The
/// New playlist sheet opens with its Name field and Done off, and every view
/// the window counts does no more SwiftUI work than its budget from the tap
/// until the app has settled.
///
/// Spec, §5.3 *Playlists*: New playlist opens the sheet, whose Done is off
/// until Name holds text.
final class NewPlaylistOpensItsSheetTests: HostedTestCase {
    @MainActor
    func testTheSheetShowsNameWithDoneOff() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        let button = try await screen.element(.button("New playlist"))
        let over = try await screen.counting("opening the New playlist sheet") {
            try await screen.activate(button)
            try await screen.untilSettled("the sheet to show Name") {
                screen.work.work(of: "IosPlaylistsNewPlaylist") != nil
            }
            return WorkBudgets.overBudget(.openNewPlaylistSheet, counter: screen.work)
        }
        _ = try await screen.element(.field("Name"))
        let done = try await screen.element(.button("Done"))
        XCTAssertFalse(done.isEnabled)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
