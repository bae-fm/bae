import XCTest

/// The person opens an album's detail, opens the album beside it in its
/// place, and closes the detail again, in the running app on a library core
/// built, with real clicks, read from the app's own recording of its grid
/// (`MotionRecording`). At each scroll place, for an album in the last row in
/// view and one in the first:
/// - the scroll stays inside the content and no two cards overlap;
/// - as the detail opens, each card below the open card that stays in view
///   shows on more than one pass on its way, and the detail's slot grows on
///   more than one pass;
/// - as another album opens in its place, every pass shows the detail where
///   it stood;
/// - the open album's card stays between where it stood before the change
///   and where it stands after, on every pass.
final class LibraryDetailMotionUITests: GridTestCase {
    override func setUp() {
        continueAfterFailure = false
    }

    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 40,
        tracks: 6
    )

    @MainActor
    func testFromTheTopOfTheListInTheLastRow() throws {
        try run(at: .top, row: .last)
    }

    @MainActor
    func testFromTheTopOfTheListInTheFirstRow() throws {
        try run(at: .top, row: .first)
    }

    @MainActor
    func testFromTheMiddleInTheLastRow() throws {
        try run(at: .middle, row: .last)
    }

    @MainActor
    func testFromTheMiddleInTheFirstRow() throws {
        try run(at: .middle, row: .first)
    }

    @MainActor
    func testFromTheEndInTheLastRow() throws {
        try run(at: .end, row: .last)
    }

    @MainActor
    func testFromTheEndInTheFirstRow() throws {
        try run(at: .end, row: .first)
    }

    private enum Row { case first, last }

    @MainActor
    private func run(at place: GridApp.Place, row: Row) throws {
        let run = try GridApp(self, albums: Self.albums)
        try run.scroll(to: place)
        let rows = run.recording.cardRows()
        let cards = try XCTUnwrap(row == .first ? rows.first : rows.last)
        let opened = cards[0].title
        let beside = cards[1].title
        var found: [String] = []

        // Open.
        var before = try XCTUnwrap(run.recording.passes().last)
        let key = try XCTUnwrap(run.recording.key(of: opened, in: before))
        var change = try run.click(
            card: opened,
            expecting: .detailOpened(opened)
        )
        var after = try XCTUnwrap(change.passes.last)
        found += Self.common("open", change, before: before, after: after)
        found += GridMotionChecks.steady(
            key,
            change.passes,
            before: before,
            after: after
        )
        found += GridMotionChecks.onTheirWay(
            change.passes,
            before: before,
            after: after,
            opened: key
        )
        found += GridMotionChecks.grows(change.passes, end: after)

        // Open the album beside it in its place.
        before = try XCTUnwrap(run.recording.passes().last)
        let besideKey = try XCTUnwrap(
            run.recording.key(of: beside, in: before)
        )
        change = try run.click(card: beside, expecting: .detailSwitched(beside))
        after = try XCTUnwrap(change.passes.last)
        found += Self.common("switch", change, before: before, after: after)
        found += GridMotionChecks.keepsDetail(change.passes, before: before)

        // Close it.
        before = try XCTUnwrap(run.recording.passes().last)
        change = try run.click(card: beside, expecting: .detailClosed(beside))
        after = try XCTUnwrap(change.passes.last)
        found += Self.common("close", change, before: before, after: after)
        found += GridMotionChecks.steady(
            besideKey,
            change.passes,
            before: before,
            after: after
        )
        XCTAssertTrue(
            found.isEmpty,
            "\(place) \(row): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
        )
    }

    private static func common(
        _ step: String,
        _ change: RecordedChange,
        before: MotionRecording.Pass,
        after: MotionRecording.Pass
    ) -> [String] {
        (GridMotionChecks.scroll(change.passes)
            + GridMotionChecks.ownRows(change.passes))
            .map { "\(step) \($0)" }
    }
}
