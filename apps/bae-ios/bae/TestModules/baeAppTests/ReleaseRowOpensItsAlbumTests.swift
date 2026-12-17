import FakeCore
import XCTest

@testable import IosServices
@testable import baeAppTestSupport

/// The person taps a release's row on a work's page, in a window of the
/// running app, over a fake core that gives the library the work Tidewater
/// Suite and the album that performs it. The album's page opens and lists its
/// tracks, and every view the window counts does no more SwiftUI work than its
/// budget from the tap until the app has settled.
///
/// Spec, §2.4, *A work's page*: the page lists the releases that perform the
/// work, each opening its album.
final class ReleaseRowOpensItsAlbumTests: HostedTestCase {
    @MainActor
    func testTheAlbumsPageListsItsTracks() async throws {
        let library = FakeLibrary(
            albums: [.twelveDiscs, .paperLanterns],
            works: [.tidewaterSuite]
        )
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .work(id: FakeWorkPage.suiteId),
            showing: .button(starting: "Paper Lanterns"),
            for: self
        )
        let row = try await screen.element(.button(starting: "Paper Lanterns"))
        let over = try await screen.counting("opening the release's album") {
            try row.activate(menus: screen.menus)
            try await screen.untilSettled("the album's page to show its track") {
                screen.work.work(of: "AlbumTrackRow") != nil
            }
            return WorkBudgets.overBudget(.openWorkRelease, counter: screen.work)
        }
        _ = try await screen.element(.button(containing: "Tidewater Suite, full"))
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "albumHead.setId" },
            [RecordedCall("albumHead.setId", FakeWorkPage.suiteReleaseAlbumId)]
        )
    }
}
