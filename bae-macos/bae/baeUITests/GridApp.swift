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

    init(
        _ test: XCTestCase,
        albums: [LibraryFixture.Album],
        defaults: [String: String] = [:]
    ) throws {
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
            defaults: defaults,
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
        let recording = self.recording
        // The card can arrive after the grid's first rows.
        _ = recording.wait { recording.card(title) != nil }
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
        // A click that the app never received, such as one that lands as the
        // window changes screen, draws no pass: make it again.
        let recording = self.recording
        let started = recording.wait(timeout: 8) {
            (recording.passes().last?.time ?? 0) > time
                || recording.has(event, since: mark)
        }
        if !started {
            try change()
        }
        let announced = recording.waitFor(event, since: mark)
        if !announced {
            // What the app said and where its grid stands, for whoever reads
            // the failure.
            let last = recording.passes().last
            print(
                "EVENTS after \(mark): \(recording.events().dropFirst(mark)); last pass motion \(last?.motion ?? false), anchor \(last?.anchor ?? "-"), detail height \(Int(last?.detail?.height ?? -1)), ids \(recording.albumIds().count); the titles of the announced album: \(recording.albumIds().filter { $0.value == (recording.events().last?["album_id"] as? String) }.map(\.key)); expected \(event)"
            )
        }
        XCTAssertTrue(announced, "the app did not announce \(event)")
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
    /// its scroll to come to rest. The end is reached in steps that stop
    /// short of it, because a wheel that scrolls past the end leaves the
    /// scroll view stretched there.
    func scroll(to place: Place) throws {
        func last() throws -> MotionRecording.Pass {
            try XCTUnwrap(recording.passes().last)
        }
        func end(of pass: MotionRecording.Pass) -> Double {
            max(0, pass.content - pass.visible.height)
        }
        func wheel(_ delta: Double) {
            app.scrollViews["album-grid"].scroll(byDeltaX: 0, deltaY: -delta)
            recording.settle()
        }
        switch place {
        case .top: return
        case .middle:
            wheel(end(of: try last()) / 2)
        case .end:
            // How far the wheel moves the grid for a delta, learned from
            // each step.
            var scale = 1.0
            for _ in 0..<8 {
                let pass = try last()
                let remaining = end(of: pass) - pass.offset
                if remaining < 1 { break }
                let delta = remaining * 0.9 / scale
                wheel(delta)
                let moved = try last().offset - pass.offset
                if moved > 1 { scale = moved / delta }
            }
            let pass = try last()
            XCTAssertEqual(
                pass.offset,
                end(of: pass),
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
