import FakeCore
import XCTest

@testable import baeAppTestSupport

/// The person opens an album's detail with a tap on its tile in the grid,
/// in a window of the running app, over a fake core that gives the library the
/// album of twelve discs and 147 tracks. The detail lists the album's tracks,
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
        let library = FakeLibrary()
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        let tile = try await screen.element(.button("Twelve Discs, Wilder Fenn"))
        let over = try await screen.counting("opening the album's detail") {
            try tile.activate(menus: screen.menus)
            try await screen.untilSettled("the detail to show its first track") {
                screen.work.work(of: "AlbumTrackRow") != nil
            }
            // The counts are read before the test reads the window's
            // accessibility tree, whose reads make views of their own.
            return WorkBudgets.overBudget(.openAlbumDetail, counter: screen.work)
        }
        _ = try await screen.element(.button(containing: "Track 1-01"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "albumHead.setId" },
            ["albumHead.setId"]
        )
    }
}
