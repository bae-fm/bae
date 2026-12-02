import XCTest

/// The running app on a library core built, driven with real clicks and
/// read from the app's own recording of its window (`MotionRecording`): it
/// clicks a card where the app's last pass drew it, and waits for the event
/// the app writes when that click's change has finished.
@MainActor
struct GridApp {
    let test: XCTestCase
    let app: XCUIApplication
    let recording: MotionRecording

    init(_ test: XCTestCase, albums: [LibraryFixture.Album]) throws {
        let folder = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: folder,
            withIntermediateDirectories: true
        )
        test.addTeardownBlock {
            try FileManager.default.removeItem(at: folder)
        }
        self.test = test
        recording = MotionRecording(folder: folder)
        app = try test.launchApp(
            library: LibraryFixture(albums: albums),
            recordingMotionIn: folder
        )
        // The grid shows its first rows before the albums arrive: wait for
        // the cards of two rows.
        let recording = self.recording
        XCTAssertTrue(
            recording.wait { recording.cardRows().count >= 2 },
            "the grid drew fewer than two rows of cards"
        )
    }

    var window: XCUIElement { app.windows.firstMatch }

    /// A real click at `point`, in points from the window's top left.
    func click(at point: CGPoint) {
        window.coordinate(withNormalizedOffset: .zero)
            .withOffset(CGVector(dx: point.x, dy: point.y))
            .click()
    }

    /// Clicks the card titled `title` where the last pass drew it, and
    /// returns the time of the click.
    @discardableResult
    func click(card title: String) throws -> CFTimeInterval {
        let card = try XCTUnwrap(
            recording.card(title),
            "\(title) is not drawn in view"
        )
        let time = CACurrentMediaTime()
        click(at: CGPoint(x: card.frame.midX, y: card.frame.midY))
        return time
    }

    /// Runs `change` and waits for `event`, which the app writes once the
    /// change has finished; returns what the app recorded from the start.
    func change(
        expecting event: MotionRecording.Event,
        _ change: () throws -> Void
    ) throws -> RecordedChange {
        let mark = recording.mark()
        let time = CACurrentMediaTime()
        try change()
        XCTAssertTrue(
            recording.waitFor(event, since: mark),
            "the app did not announce \(event)"
        )
        return RecordedChange(
            frames: recording.frames().filter { $0.time >= time },
            passes: recording.passes().filter { $0.time >= time }
        )
    }

    /// Runs `change` and waits until the grid's last pass satisfies `done`
    /// with no motion running, for a change that has no event of its own;
    /// returns what the app recorded from the start.
    func change(
        until done: @escaping @Sendable (MotionRecording.Pass) -> Bool,
        perform change: () throws -> Void
    ) throws -> RecordedChange {
        let time = CACurrentMediaTime()
        try change()
        let recording = self.recording
        XCTAssertTrue(
            recording.wait {
                guard let pass = recording.passes().last else { return false }
                return pass.time > time && !pass.motion && done(pass)
            },
            "the grid did not show the change"
        )
        XCTAssertTrue(
            recording.wait {
                guard let last = recording.lastChangingPassTime() else {
                    return true
                }
                return (recording.frames().last?.time ?? 0) > last
            }
        )
        return RecordedChange(
            frames: recording.frames().filter { $0.time >= time },
            passes: recording.passes().filter { $0.time >= time }
        )
    }

    /// Clicks the card titled `title` and waits for `event`.
    func click(
        card title: String,
        expecting event: MotionRecording.Event
    ) throws -> RecordedChange {
        try change(expecting: event) { try click(card: title) }
    }
}

/// The recording of one change: the frames and passes from the change on.
struct RecordedChange {
    let frames: [MotionRecording.Frame]
    let passes: [MotionRecording.Pass]
}

extension GridApp {
    /// A scroll place the grid stands at.
    enum Place: CustomStringConvertible {
        case top
        /// Half way down the content.
        case middle
        case end

        var description: String {
            switch self {
            case .top: "top"
            case .middle: "middle"
            case .end: "end"
            }
        }
    }

    /// Scrolls the grid to `place` with the person's wheel, and waits for
    /// its scroll to come to rest.
    func scroll(to place: Place) throws {
        let pass = try XCTUnwrap(recording.passes().last)
        let span = max(0, pass.content - pass.visible.height)
        switch place {
        case .top: return
        case .middle:
            app.scrollViews["album-grid"]
                .scroll(byDeltaX: 0, deltaY: -span / 2)
        case .end:
            // The end key scrolls with no overshoot to bounce back from.
            app.scrollViews["album-grid"].click()
            app.typeKey(.end, modifierFlags: [])
        }
        recording.settle()
        if place == .end {
            let last = try XCTUnwrap(recording.passes().last)
            XCTAssertEqual(
                last.offset,
                max(0, last.content - last.visible.height),
                accuracy: 1,
                "the grid did not scroll to its end"
            )
        }
    }

    /// Opens the side pane or closes it, and waits for the app to announce
    /// that its motion has rested.
    func toggleSidePane(opening: Bool) throws -> RecordedChange {
        try change(expecting: opening ? .sidePaneOpened : .sidePaneClosed) {
            window.buttons["Queue"].click()
        }
    }
}
