import XCTest

/// Every motion of the album grid draws on every display frame, in the
/// running app on a library core built, read from the app's own recording of
/// its layout passes (`MotionRecording`): between two passes of a motion lies
/// at most one and a half display frames, and no pass takes longer than a
/// display frame. The test prints each motion's numbers.
final class LibraryFrameTimeUITests: GridTestCase {
    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 40,
        tracks: 8
    )

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testEveryMotionDrawsOnEveryDisplayFrame() throws {
        let run = try GridApp(self, albums: Self.albums)
        let cards = try XCTUnwrap(run.recording.cardRows().first)
        var found: [String] = []
        func judge(_ step: String, _ change: RecordedChange, startGaps: Int = 2)
        {
            found += GridMotionChecks.hitches(
                step,
                change.passes,
                ticks: run.recording.ticks(),
                startGaps: startGaps
            )
        }
        judge(
            "open",
            try run.click(
                card: cards[0].title,
                expecting: .detailOpened(cards[0].title)
            )
        )
        judge(
            "switch in the row",
            try run.click(
                card: cards[1].title,
                expecting: .detailSwitched(cards[1].title)
            )
        )
        judge(
            "close",
            try run.click(
                card: cards[1].title,
                expecting: .detailClosed(cards[1].title)
            )
        )
        // The pane mounts its content in its first frames.
        judge(
            "side pane opens",
            try run.toggleSidePane(opening: true),
            startGaps: 4
        )
        judge(
            "side pane closes",
            try run.toggleSidePane(opening: false),
            startGaps: 4
        )
        let before = try XCTUnwrap(run.recording.passes().last)
        judge(
            "group",
            try run.change(
                until: { [content = before.content] in
                    abs($0.content - content) > 1
                },
                perform: { run.window.checkBoxes["Group by artist"].click() }
            )
        )
        XCTAssertTrue(
            found.isEmpty,
            "\(found.count) slow frames: \(found.prefix(10).joined(separator: " / "))"
        )
    }
}
