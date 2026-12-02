import XCTest

/// The person closes an open detail in each way the app offers, in the
/// running app on a library core built, read from the app's own recording of
/// its grid (`MotionRecording`). However the detail closes, it closes as its
/// row does: the slot shrinks on more than one pass, on the detail's spring.
final class LibraryClosePathsUITests: XCTestCase {
    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 12,
        tracks: 6
    )

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testTheCloseButtonClosesOnTheSpring() throws {
        try close { run in run.window.buttons["Close"].firstMatch.click() }
    }

    @MainActor
    func testEscapeClosesOnTheSpring() throws {
        try close { run in run.window.typeKey(.escape, modifierFlags: []) }
    }

    @MainActor
    private func close(_ way: @escaping (GridApp) -> Void) throws {
        let run = try GridApp(self, albums: Self.albums)
        let title = try XCTUnwrap(run.recording.cardRows().first?.first).title
        _ = try run.click(card: title, expecting: .detailOpened(title))
        let before = try XCTUnwrap(run.recording.passes().last)
        let closed = try run.change(expecting: .detailClosed(title)) {
            way(run)
        }
        let found =
            GridMotionChecks.shrinks(closed.passes, before: before)
            + GridMotionChecks.scroll(closed.passes)
        XCTAssertTrue(
            found.isEmpty,
            found.prefix(4).joined(separator: " / ")
        )
    }
}
