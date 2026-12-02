import XCTest

/// The person turns Group by artist on and off and sorts the list up and
/// down, in the running app on a library core built, with real clicks, read
/// from the app's own recording of its grid (`MotionRecording`). At each
/// scroll place, with no album open and with one open in view:
/// - the scroll stays inside the content and no two cards overlap;
/// - the card on top before the change keeps its height on screen on every
///   pass, unless the scroll comes to rest at the content's start or end,
///   where the scroll cannot keep it there.
final class LibraryListChangeUITests: XCTestCase {
    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 40,
        tracks: 4
    )

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testGroupingAtTheTop() throws { try regroup(at: .top, open: false) }

    @MainActor
    func testGroupingInTheMiddle() throws {
        try regroup(at: .middle, open: false)
    }

    @MainActor
    func testGroupingInTheMiddleWithADetailOpen() throws {
        try regroup(at: .middle, open: true)
    }

    @MainActor
    func testSortingAtTheTop() throws { try resort(at: .top, open: false) }

    @MainActor
    func testSortingInTheMiddle() throws {
        try resort(at: .middle, open: false)
    }

    @MainActor
    func testSortingInTheMiddleWithADetailOpen() throws {
        try resort(at: .middle, open: true)
    }

    @MainActor
    private func prepared(at place: GridApp.Place, open: Bool) throws -> GridApp
    {
        let run = try GridApp(self, albums: Self.albums)
        try run.scroll(to: place)
        if open {
            let title = try XCTUnwrap(run.recording.cardRows().first?.first)
                .title
            _ = try run.click(card: title, expecting: .detailOpened(title))
        }
        return run
    }

    @MainActor
    private func regroup(at place: GridApp.Place, open: Bool) throws {
        let run = try prepared(at: place, open: open)
        var found: [String] = []
        for grouped in [true, false] {
            let before = try XCTUnwrap(run.recording.passes().last)
            let change = try run.change(
                until: { pass in
                    pass.slots.keys.contains { $0.hasPrefix("heading(") }
                        == grouped
                },
                perform: { run.window.checkBoxes["Group by artist"].click() }
            )
            found += Self.problems(
                grouped ? "group" : "ungroup",
                change,
                before: before
            )
        }
        XCTAssertTrue(
            found.isEmpty,
            "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
        )
    }

    @MainActor
    private func resort(at place: GridApp.Place, open: Bool) throws {
        let run = try prepared(at: place, open: open)
        var found: [String] = []
        for step in ["down", "up"] {
            let before = try XCTUnwrap(run.recording.passes().last)
            let top = GridMotionChecks.cards(before)
                .min { $0.value.minY < $1.value.minY }?
                .key
            let change = try run.change(
                until: { pass in
                    GridMotionChecks.cards(pass)
                        .min { $0.value.minY < $1.value.minY }?
                        .key != top
                },
                // The arrow's label names the direction the list sorts in.
                perform: {
                    let arrow = run.window.buttons["Ascending"]
                    (arrow.exists ? arrow : run.window.buttons["Descending"])
                        .click()
                }
            )
            found += Self.problems(
                "sort \(step)",
                change,
                before: before
            )
        }
        XCTAssertTrue(
            found.isEmpty,
            "\(place): \(found.count) problems: \(found.prefix(8).joined(separator: " / "))"
        )
    }

    private static func problems(
        _ step: String,
        _ change: RecordedChange,
        before: MotionRecording.Pass
    ) -> [String] {
        let end = change.passes.last
        var found =
            GridMotionChecks.scroll(change.passes)
            + GridMotionChecks.ownRows(change.passes)
        if let end, end.offset > 0.5,
            end.offset < end.content - end.visible.height - 0.5,
            let top = GridMotionChecks.cards(before)
                .min(by: { $0.value.minY < $1.value.minY })
        {
            found += GridMotionChecks.steady(
                top.key,
                change.passes,
                before: before,
                after: before
            )
        }
        return found.map { "\(step) \($0)" }
    }
}
