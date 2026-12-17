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
final class AlbumDetailOpensTests: HostedTestCase {
    @MainActor
    func testTheDetailListsItsTracksWithinTheWorkBudget() async throws {
        let library = FakeLibrary()
        let screen = try await HostedScreen.fakeLibrary(
            library,
            showing: "Twelve Discs, Wilder Fenn",
            for: self
        )
        let tile = try await screen.element(.button("Twelve Discs, Wilder Fenn"))
        try await screen.checkWork(.openAlbumDetail) {
            try tile.activate(menus: screen.menus)
        }
        XCTAssertNotNil(
            screen.find(.button(containing: "Track 1-01")),
            "The album detail should show its first track."
        )
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "albumHead.setId" },
            ["albumHead.setId"]
        )
    }
}
