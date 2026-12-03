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
    let budget: TimeBudget

    init(
        _ test: XCTestCase,
        albums: [LibraryFixture.Album],
        defaults: [String: String] = [:]
    ) throws {
        _ = QuiescenceSkip.installed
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
        let budget = TimeBudget()
        self.budget = budget
        test.addTeardownBlock { budget.assertTotal() }
        recording = MotionRecording(folder: folder)
        app = try budget.step("launch the app", limited: false) {
            try test.launchApp(
                library: LibraryFixture(albums: albums),
                defaults: defaults,
                recordingMotionIn: folder
            )
        }
        // The app records its window from its first frames; when it cannot,
        // the test says why instead of waiting for pictures.
        let recording = self.recording
        budget.step("wait for the app to record its window") {
            XCTAssertTrue(
                recording.wait(timeout: 20) {
                    recording.started || recording.failure != nil
                },
                "the app did not start recording its window"
            )
        }
        XCTAssertNil(recording.failure, "the app could not record its window")
        // The grid shows its first rows before the albums arrive: wait for
        // the cards of two rows.
        budget.step("wait for the first two rows of cards") {
            XCTAssertTrue(
                recording.wait(timeout: 20) {
                    recording.cardRows().count >= 2
                },
                "the grid drew fewer than two rows of cards"
            )
        }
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
        try budget.step("change, waiting for \(event)") {
            try changeExpecting(event, change)
        }
    }

    private func changeExpecting(
        _ event: MotionRecording.Event,
        _ change: () throws -> Void
    ) throws -> RecordedChange {
        let mark = recording.mark()
        let time = CACurrentMediaTime()
        try change()
        let performed = CACurrentMediaTime()
        let announced = recording.waitFor(event, since: mark)
        let seen = CACurrentMediaTime()
        defer {
            let posted = recording.events().dropFirst(mark).last
            func ms(_ value: Double) -> Int { Int((value - time) * 1000) }
            print(
                "TIMING \(event): change returned at \(ms(performed)) ms, event posted at \((posted?["posted"] as? Double).map(ms) ?? -1) ms, written at \((posted?["written"] as? Double).map(ms) ?? -1) ms, seen at \(ms(seen)) ms, step ends at \(ms(CACurrentMediaTime())) ms"
            )
        }
        if !announced {
            // What the app said and where its grid stands, for whoever reads
            // the failure.
            let last = recording.passes().last
            print(
                "EVENTS after \(mark): \(recording.events().dropFirst(mark)); last pass motion \(last?.motion ?? false), anchor \(last?.anchor ?? "-"), detail height \(Int(last?.detail?.height ?? -1)); expected \(event)"
            )
        }
        XCTAssertTrue(announced, "the app did not announce \(event)")
        recording.picturesCatchUp()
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
        try budget.step("change, waiting for the grid to show it") {
            try changeUntil(done, change)
        }
    }

    private func changeUntil(
        _ done: @escaping @Sendable (MotionRecording.Pass) -> Bool,
        _ change: () throws -> Void
    ) throws -> RecordedChange {
        let time = CACurrentMediaTime()
        try change()
        let recording = self.recording
        XCTAssertTrue(
            recording.wait(timeout: 10) {
                guard let pass = recording.passes().last else { return false }
                return pass.time > time && !pass.motion && done(pass)
            },
            "the grid did not show the change"
        )
        recording.picturesCatchUp()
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
        try budget.step("scroll to the \(place)") { try scrolling(to: place) }
    }

    private func scrolling(to place: Place) throws {
        func last() throws -> MotionRecording.Pass {
            try XCTUnwrap(recording.passes().last)
        }
        func end(of pass: MotionRecording.Pass) -> Double {
            max(0, pass.content - pass.visible.height)
        }
        func wheel(_ delta: Double) {
            let began = CACurrentMediaTime()
            app.scrollViews["album-grid"].scroll(byDeltaX: 0, deltaY: -delta)
            let scrolled = CACurrentMediaTime()
            defer {
                print(
                    "WHEEL scroll call \(Int((scrolled - began) * 1000)) ms, settle \(Int((CACurrentMediaTime() - scrolled) * 1000)) ms"
                )
            }
            XCTAssertTrue(
                recording.settle(),
                "the grid kept laying out for 4 s after a scroll"
            )
        }
        switch place {
        case .top: return
        case .middle:
            wheel(end(of: try last()) / 2)
        case .end:
            // How far the wheel moves the grid for a delta, learned from
            // each step.
            var scale = 1.0
            for step in 0..<8 {
                let pass = try last()
                let remaining = end(of: pass) - pass.offset
                if remaining < 1 { break }
                // The first turn only learns the scale: a turn that is too
                // long scrolls past the end.
                let delta = remaining * (step == 0 ? 0.7 : 0.97) / scale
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

/// How long a grid UI test and each of its steps may take: the whole test,
/// launch included, takes at most `testLimit` seconds and no step more than
/// `stepLimit`, except the launch, which XCUITest's own set-up of its
/// automation session takes 2 to 8 s of on a busy machine and counts only
/// toward the test's. A test past a limit fails and names the step that used the
/// time.
final class TimeBudget: @unchecked Sendable {
    static let testLimit: TimeInterval = 10
    static let stepLimit: TimeInterval = 4

    private let start = CACurrentMediaTime()
    private var steps: [(name: String, seconds: TimeInterval)] = []

    /// Runs `body` as the step `name`.
    func step<Result>(
        _ name: String,
        limited: Bool = true,
        _ body: () throws -> Result
    ) rethrows -> Result {
        let began = CACurrentMediaTime()
        defer {
            let seconds = CACurrentMediaTime() - began
            steps.append((name, seconds))
            if limited, seconds > Self.stepLimit {
                XCTFail(
                    "the step \"\(name)\" took \(String(format: "%.1f", seconds)) s, over \(Int(Self.stepLimit)) s"
                )
            }
        }
        return try body()
    }

    /// Fails when the test took longer than its limit, naming the steps by
    /// the time they used.
    func assertTotal() {
        let total = CACurrentMediaTime() - start
        print(
            "STEPS \(String(format: "%.1f", total)) s: "
                + steps.map {
                    "\($0.name) \(String(format: "%.1f", $0.seconds))"
                }
                .joined(separator: ", ")
        )
        guard total > Self.testLimit else { return }
        let slowest = steps.sorted { $0.seconds > $1.seconds }.prefix(3)
            .map { "\($0.name) \(String(format: "%.1f", $0.seconds)) s" }
            .joined(separator: ", ")
        XCTFail(
            "the test took \(String(format: "%.1f", total)) s, over \(Int(Self.testLimit)) s; slowest steps: \(slowest)"
        )
    }
}
