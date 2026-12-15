import XCTest

@testable import baeAppTestSupport

/// The person opens an album's detail with a tap on its tile in the grid,
/// in a window of the running app: the album of twelve discs and 147 tracks
/// (apps/bae-ios/hosted-tests-library.py). The detail lists the album's tracks,
/// and every view the window counts (`ViewWorkCounter`) does no more SwiftUI
/// work than its budget (`WorkBudgets`) from the tap until the app has
/// settled.
///
/// Spec, §2.4, *A release's tracks*: the page lists the release's tracks in a
/// group for each disc; §11.6: each view's work in an interaction stays
/// within its budget.
final class AlbumDetailOpensTests: XCTestCase {
    @MainActor
    func testTheDetailListsItsTracksWithinTheWorkBudget() async throws {
        let screen = try await HostedScreen.library(for: self)
        // The playing bar shows the track core restored: the library has
        // opened its playback.
        _ = try await screen.playingTitle()
        // The sync pass that opening the library starts sends the grid's bar
        // its values on its own schedule, not as the tap's work.
        try await screen.untilNothingSyncs()
        // The grid's covers decode and its reads answer in turns of their
        // own, which are not the interaction's work.
        try await screen.untilSettled("the grid to settle")
        let tile = try await screen.element(.button("Twelve Discs, Wilder Fenn"))
        screen.work.startInteraction()
        try tile.activate(menus: screen.menus)
        try await screen.untilSettled("the detail to show its first track") {
            screen.work.work(of: "AlbumTrackRow") != nil
        }
        // The counts are read before the test reads the window's
        // accessibility tree, whose reads make views of their own.
        let over = WorkBudgets.overBudget(.openAlbumDetail, counter: screen.work)
        _ = try await screen.element(.button(containing: "Track 1-01"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
