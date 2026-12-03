import XCTest

/// The person turns Group by artist on and off and sorts the list up and
/// down, in the running app on a library core built, with real clicks, read
/// from the app's own recording of its grid (`MotionRecording`). At each
/// scroll place, with no album open and with one open in view:
/// - the scroll stays inside the content and no two cards overlap;
/// - the card on top before the change keeps its height on screen on every
///   pass, unless the scroll comes to rest at the content's start or end,
///   where the scroll cannot keep it there.
///
/// A test with an album open makes the first change only (a test's time
/// limit), and the tests with none open make both.
final class LibraryListChangeUITests: GridTestCase {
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

    /// The list's sort as the app starts with it: newest added first.
    private static let newestFirst = storedDefault(
        json: #"[{"field":{"dateAdded":{}},"direction":{"descending":{}}}]"#
    )

    @MainActor
    private func prepared(at place: GridApp.Place, open: Bool) throws -> GridApp
    {
        let run = try GridApp(
            self,
            albums: Self.albums,
            defaults: ["librarySortCriteria": Self.newestFirst]
        )
        // The app saves the sort the person picks in the user defaults of
        // whoever runs the test, which every later run of the app reads:
        // leave the sort as it started, whatever the test did.
        addTeardownBlock {
            MainActor.assumeIsolated {
                let arrow = run.window.buttons["Ascending"]
                if arrow.exists { arrow.click() }
            }
        }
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
        for grouped in [true, false].prefix(open ? 1 : 2) {
            let before = try XCTUnwrap(run.recording.passes().last)
            let change = try run.change(
                // Headings make the grouped content taller.
                until: { [content = before.content] pass in
                    abs(pass.content - content) > 1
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
        for step in ["down", "up"].prefix(open ? 1 : 2) {
            let before = try XCTUnwrap(run.recording.passes().last)
            let top = GridMotionChecks.topCard(before)?.key
            let change = try run.change(
                until: { pass in
                    GridMotionChecks.topCard(pass)?.key != top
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
            end.offset < end.content - end.visible.height - 0.5
        {
            // The grid keeps its anchor where it stands on screen: the
            // detail, or the card of an album.
            if before.anchor == "detail" {
                found += GridMotionChecks.keepsDetail(
                    change.passes,
                    before: before
                )
            }
            else if before.anchor.hasPrefix("album "),
                let held = GridMotionChecks.card(
                    ofAlbum: String(before.anchor.dropFirst(6)),
                    in: before
                )
            {
                found += GridMotionChecks.steady(
                    held.key,
                    change.passes,
                    before: before,
                    after: before
                )
            }
        }
        if !found.isEmpty,
            let top = GridMotionChecks.card(
                ofAlbum: String(before.anchor.dropFirst(6)),
                in: before
            )
        {
            // Where the card stands on every pass, for whoever reads it.
            let trace = change.passes.map { pass in
                let y =
                    GridMotionChecks.slot(top.key, in: pass)
                    .map { String(Int($0.minY)) } ?? "-"
                return
                    "\(GridMotionChecks.at(pass)) y\(y) off\(Int(pass.offset)) content\(Int(pass.content)) \(pass.motion ? "moving" : "still")"
            }
            print(
                "TRACE \(step) anchored card before at \(Int(top.frame.minY)): \(trace.joined(separator: " | "))"
            )
        }
        return found.map { "\(step) \($0)" }
    }
}
