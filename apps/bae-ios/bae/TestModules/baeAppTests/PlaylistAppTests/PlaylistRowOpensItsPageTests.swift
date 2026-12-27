import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person taps a playlist's row on the Playlists screen, in a window of
/// the running app. The playlist's page opens with its options and its
/// entries, and every view the window counts does no more SwiftUI work than
/// its budget from the tap until the app has settled.
///
/// Spec, §5.3 *Playlists*: a playlist's row opens its page.
final class PlaylistRowOpensItsPageTests: HostedTestCase {
    @MainActor
    func testThePageListsTheEntries() async throws {
        let library = FakeLibrary.withPlaylists()
        let screen = try await HostedScreen.playlists(over: library, for: self)
        let row = try await screen.element(.button(starting: "Night Drive"))
        let over = try await screen.counting("opening the playlist's page") {
            try await screen.activate(row)
            try await screen.untilSettled("the page to list its entries") {
                screen.work.work(of: "PlaylistEntries") != nil
            }
            return WorkBudgets.overBudget(.openPlaylist, counter: screen.work)
        }
        _ = try await screen.element(.button("Playlist options"))
        _ = try await screen.element(.button(starting: "Harbor Lights"))
        _ = try await screen.element(.button(starting: "Second Floor"))
        _ = try await screen.element(.button(starting: "Last Exit"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
