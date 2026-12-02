import XCTest

/// The person opens an album whose detail is taller than the grid's visible
/// area, and closes it, in the running app on a library core built, with real
/// clicks. The app records its own window (`MotionRecording`); on every
/// picture that shows the detail's panel, the panel's top edge stands at its
/// slot's top, so the panel opens and closes with its row and is never drawn
/// above it.
final class LibraryPanelMotionUITests: XCTestCase {
    /// Tracks enough to make the detail taller than the visible area.
    private static let tracks = 60

    private static let albums = (0..<12)
        .map { index in
            LibraryFixture.Album(
                title: String(format: "Album %02d", index),
                artists: ["Artist"],
                tracks: (1...(index == 11 ? tracks : 3))
                    .map { String(format: "Album %02d Track %d", index, $0) }
            )
        }

    override func setUp() {
        continueAfterFailure = false
        executionTimeAllowance = 240
    }

    @MainActor
    func testPanelStaysAtTheTopOfItsRowAsItOpensAndCloses() throws {
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true
        )
        addTeardownBlock { try FileManager.default.removeItem(at: folder) }
        let recording = MotionRecording(folder: folder)
        let app = try launchApp(
            library: LibraryFixture(albums: Self.albums),
            recordingMotionIn: folder
        )
        let grid = AlbumGrid(app: app)
        XCTAssertTrue(waitUntil { recording.started && grid.shows("Album 11") })
        // The newest album is first in the grid.
        let title = "Album 11"
        let card = grid.scrollView.staticTexts
            .matching(NSPredicate(format: "value == %@", title))
            .firstMatch

        let opened = recording.clickAndRest(card, grid: grid, in: self)
        let slot = try XCTUnwrap(opened.passes.last?.detail)
        let x = Int(slot.maxX) - 12
        let last = try XCTUnwrap(opened.frames.last?.pixels())
        let panel = last.colour(x: x, y: Int(slot.minY) + 20)
        // The panel's drawn top stands a fixed distance below its slot's
        // top at rest, which every frame keeps.
        let inset =
            try XCTUnwrap(last.run(x: x, colour: panel)).lowerBound
            - Int(slot.minY)
        var found = opened.offTop("open", panel: panel, x: x, inset: inset)

        // The open card, clicked again, closes the detail.
        let closed = recording.afterRest(in: self) { card.click() }
        found += closed.offTop("close", panel: panel, x: x, inset: inset)
        XCTAssertTrue(
            found.isEmpty,
            "\(found.count) frames draw the panel off its slot's top: \(found.prefix(10).joined(separator: " / "))"
        )
    }
}

/// The recording of one change: the frames and passes from the change on.
struct RecordedChange {
    let frames: [MotionRecording.Frame]
    let passes: [MotionRecording.Pass]

    /// The pictures whose panel, found by its colour down column `x`, has its
    /// top anywhere but at its slot's top.
    func offTop(_ step: String, panel: [UInt8], x: Int, inset: Int)
        -> [String]
    {
        let first = frames.first?.time ?? 0
        return frames.compactMap { frame in
            guard
                let pass = passes.last(where: { $0.time <= frame.time }),
                let slot = pass.detail, slot.height > Double(inset) + 24,
                let pixels = frame.pixels(),
                let run = pixels.run(
                    x: x,
                    containing: Int(max(slot.minY, pass.visible.minY))
                        + inset + 12,
                    colour: panel
                )
            else { return nil }
            // The panel draws only inside the visible area.
            let top = max(Double(run.lowerBound), pass.visible.minY)
            let slotTop = max(slot.minY, pass.visible.minY) + Double(inset)
            return abs(top - slotTop) > 2
                ? "\(step) t=\(Int((frame.time - first) * 1000))ms: the panel's top is at \(Int(top)), its slot's at \(Int(slotTop))"
                : nil
        }
    }
}

extension MotionRecording {
    /// Clicks `element`, waits until the grid rests, and returns what was
    /// recorded from the click on.
    @MainActor
    func clickAndRest(
        _ element: XCUIElement,
        grid: AlbumGrid,
        in test: XCTestCase
    ) -> RecordedChange {
        afterRest(in: test) { element.click() }
    }

    /// Runs `change`, waits until the grid has not changed for half a second,
    /// and returns what was recorded from the change on.
    @MainActor
    func afterRest(
        in test: XCTestCase,
        _ change: () -> Void
    ) -> RecordedChange {
        let before = CACurrentMediaTime()
        change()
        // Passes run on while a motion runs; the grid rests once no pass came
        // for half a second and its last one shows no motion.
        let rested = XCTWaiter.wait(
            for: [
                XCTNSPredicateExpectation(
                    predicate: NSPredicate { _, _ in
                        let passes = self.passes().filter { $0.time >= before }
                        guard let last = passes.last else { return false }
                        return CACurrentMediaTime() - last.time > 0.5
                            && !last.motion
                    },
                    object: nil
                )
            ],
            timeout: 20
        )
        if rested != .completed {
            XCTFail("the grid did not rest within 20 seconds of the change")
        }
        return RecordedChange(
            frames: frames().filter { $0.time >= before },
            passes: passes().filter { $0.time >= before }
        )
    }
}
