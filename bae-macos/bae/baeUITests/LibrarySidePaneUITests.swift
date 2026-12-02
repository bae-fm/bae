import XCTest

/// The person opens the side pane and closes it, in the running app on a
/// library core built, read from the app's own recording of its grid
/// (`MotionRecording`). At each scroll place, with an album's detail open
/// and without:
/// - the scroll stays inside the content;
/// - every card moves and resizes from its place before the toggle to its
///   place after it in a straight line, as far along as the pane has come
///   on every pass, with no jump;
/// - the heading's left edge stands where the cards' does on every pass;
/// - no picture of the window shows a card blank;
/// - the pane closing brings every card back to where it stood.
final class LibrarySidePaneUITests: XCTestCase {
    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 40,
        tracks: 4
    )

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testAtTheTop() throws { try run(at: .top, open: false) }

    @MainActor
    func testInTheMiddle() throws { try run(at: .middle, open: false) }

    @MainActor
    func testAtTheEnd() throws { try run(at: .end, open: false) }

    @MainActor
    func testInTheMiddleWithADetailOpen() throws {
        try run(at: .middle, open: true)
    }

    @MainActor
    private func run(at place: GridApp.Place, open: Bool) throws {
        let run = try GridApp(self, albums: Self.albums)
        try run.scroll(to: place)
        if open {
            let title = try XCTUnwrap(run.recording.cardRows().first?.first)
                .title
            _ = try run.click(card: title, expecting: .detailOpened(title))
        }
        let start = try XCTUnwrap(run.recording.passes().last)
        var found: [String] = []
        // The pane opens and closes three times: a picture that shows a
        // card blank is rare.
        for round in 1...3 {
            for opening in [true, false] {
                let step = "round \(round) \(opening ? "open" : "close")"
                let before = try XCTUnwrap(run.recording.passes().last)
                let change = try run.toggleSidePane(opening: opening)
                let after = try XCTUnwrap(change.passes.last)
                found +=
                    (GridMotionChecks.scroll(change.passes)
                    + GridMotionChecks.followsPane(
                        change.passes,
                        before: before,
                        after: after
                    )
                    + GridMotionChecks.headingFollowsCards(
                        change.passes,
                        before: before,
                        after: after
                    )
                    + GridMotionChecks.blankCards(change)
                    + (opening
                        ? [] : GridMotionChecks.cardsBack(after, to: start)))
                    .map { "\(step) \($0)" }
            }
        }
        XCTAssertTrue(
            found.isEmpty,
            "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
        )
    }
}
