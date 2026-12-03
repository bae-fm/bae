import XCTest

/// The person scrolls the grid with the wheel, in the running app on a
/// library core built, read from the app's own recording of its grid
/// (`MotionRecording`). The library's heading collapses as the grid scrolls
/// and nothing moves once the scroll rests: after the last pass that changed
/// the scroll offset, every pass shows the heading and every card where that
/// pass does, including a scroll that rests with the heading half collapsed.
final class LibraryHeadingUITests: GridTestCase {
    private static let albums = LibraryDetailSwitchUITests.albums(
        count: 40,
        tracks: 3
    )

    override func setUp() {
        continueAfterFailure = false
    }

    @MainActor
    func testNothingMovesAfterAScrollThatRestsHalfCollapsed() throws {
        try scroll(by: 30)
    }

    @MainActor
    func testNothingMovesAfterAScrollPastTheCollapse() throws {
        try scroll(by: 300)
    }

    @MainActor
    private func scroll(by delta: Double) throws {
        let run = try GridApp(self, albums: Self.albums)
        let time = CACurrentMediaTime()
        run.app.scrollViews["album-grid"].scroll(byDeltaX: 0, deltaY: -delta)
        XCTAssertTrue(
            run.recording.settle(),
            "the grid kept laying out for 4 s after a scroll"
        )
        let passes = run.recording.passes().filter { $0.time >= time }
        let lastMove = try XCTUnwrap(
            passes.indices.last {
                $0 > 0 && passes[$0].offset != passes[$0 - 1].offset
            },
            "the grid did not scroll"
        )
        // The heading answers the scroll in the next frame or two; what moves
        // later than that moves after the scroll rested.
        let moved = passes[lastMove]
        let late = passes[lastMove...].filter { $0.time > moved.time + 0.1 }
        let rest = late.first ?? moved
        let found =
            late
            .compactMap { pass -> String? in
                if let heading = pass.heading, let was = rest.heading,
                    GridMotionChecks.distance(heading, was) > 0.5
                {
                    return
                        "\(GridMotionChecks.at(pass)): the heading moved from \(was) to \(heading) after the scroll rested"
                }
                let shifted = pass.slots.first { key, frame in
                    rest.slots[key]
                        .map {
                            GridMotionChecks.distance($0, frame) > 0.5
                        } ?? false
                }
                return shifted.map {
                    "\(GridMotionChecks.at(pass)): \($0.key) moved after the scroll rested"
                }
            }
        XCTAssertTrue(
            found.isEmpty,
            "\(found.count) passes: \(found.prefix(6).joined(separator: " / "))"
        )
    }
}
