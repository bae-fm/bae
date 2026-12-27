import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Foundation

@testable import ShotsHarness
@testable import baeTestSupport

extension Wait {
    /// What a grid test waited for did not happen within its limit, or
    /// held only when the limit came: nothing told the wait of the change.
    struct Overdue: Error, CustomStringConvertible {
        let what: String
        let seconds: Double
        var heldUnseen = false

        var description: String {
            heldUnseen
                ? "waited \(seconds) s for \(what), which held only when the limit came: name a notice for what the condition reads"
                : "waited \(seconds) s for \(what)"
        }
    }

    /// Return once `condition` holds, as `until(notices:_:)` does, or throw
    /// `Overdue` naming `what` when `seconds` have passed first: an event
    /// the app announces comes within the longest spring and a margin, so a
    /// test whose event does not come fails after that and says what it
    /// waited for, in place of waiting out the hang guard. The condition is
    /// read again when observation or one of `notices` reports a change; one
    /// that first holds at the limit read something neither reports, and
    /// fails too. An error the condition throws ends the wait with it.
    @MainActor
    static func until(
        _ what: @autoclosure () -> String,
        within seconds: Double = 5,
        notices: [Notice] = [],
        _ condition: @MainActor () throws -> Bool
    ) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        try await until(notices: notices + [Notice(deadline: deadline)]) {
            let holds = try condition()
            if ContinuousClock.now >= deadline {
                throw Overdue(what: what(), seconds: seconds, heldUnseen: holds)
            }
            return holds
        }
    }

    /// Return once `condition` holds, read at once and at each idle of the
    /// main run loop, in an autorelease pool of its own, and throw what
    /// `nextIdle` throws when `end` passes first.
    @MainActor
    static func untilIdle(
        before end: ContinuousClock.Instant,
        file: StaticString,
        line: UInt,
        _ condition: @MainActor () throws -> Bool
    ) async throws {
        while true {
            if try autoreleasepool(invoking: condition) { return }
            try await nextIdle(before: end, file: file, line: line)
        }
    }
}

extension Wait {
    /// What the app was doing when a wait for it to settle ran out.
    struct Unsettled: Error, CustomStringConvertible {
        let what: String
        let busy: String

        var description: String {
            "The wait for \(what) timed out. At the end, \(busy)."
        }
    }

    /// The app settled and the wait's condition did not hold. A wait on the
    /// fake core also says which calls and reads waited in the fake then.
    private struct SettledWithoutResult: Error, CustomStringConvertible {
        let what: String
        var waitingInFake: (calls: [RecordedCall], reads: [RecordedCall])?

        var description: String {
            let settled =
                "The app settled, and the condition of the wait for \(what) did not hold."
            guard let waitingInFake else { return settled }
            return """
                \(settled) Calls that waited in the fake: \
                \(Self.listed(waitingInFake.calls)). Reads that waited in the \
                fake: \(Self.listed(waitingInFake.reads)).
                """
        }

        private static func listed(_ entries: [RecordedCall]) -> String {
            entries.isEmpty
                ? "none" : entries.map(\.description).joined(separator: ", ")
        }
    }

    /// The one wait of the hosted tests: return once the app has settled
    /// after an interaction (`Settled`) and `condition` holds, or throw
    /// `Unsettled` naming `what` and what still ran when `seconds` have
    /// passed first.
    ///
    /// The wait reads the app after each display frame of `window`, at the
    /// next idle of the main run loop: a Core Animation animation runs, and
    /// core hands a change to its reads, off the main thread, with nothing
    /// that wakes the main run loop, so a frame wakes it. Each hand-off and
    /// each read a view schedules is counted until it is done, so the app has
    /// settled once a reading finds nothing running, and `condition` is read
    /// then. A window that is not visible, has no screen or is empty gets no
    /// frames: from the moment it is so, the wait reads its work at each idle
    /// instead.
    /// `core` is the open library's service, nil where the window reads
    /// fixtures.
    @MainActor
    static func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        window: NSWindow,
        core: BaeKitServices.AppService?,
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        try await waitForSettlement(
            what,
            window: window,
            before: { end },
            source: (file, line),
            reading: {
                Settled.unsettled(window: window, core: core)
            }
        )
        guard try autoreleasepool(invoking: condition) else {
            throw SettledWithoutResult(what: what())
        }
    }

    /// As `untilSettled(core:)`, over the started bae, which the wait reads
    /// again at each reading: the library it has open, and the open, close
    /// or reset of a library it runs. An interaction that changes the open
    /// library replaces the library's service, and the app has settled only
    /// once its new library's reads and core's work on them are done.
    @MainActor
    static func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        window: NSWindow,
        app: any RunningAppHost,
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        try await waitForSettlement(
            what,
            window: window,
            before: { end },
            source: (file, line),
            reading: {
                Settled.unsettled(
                    window: window,
                    core: app.core,
                    libraryChange: app.libraryChange
                )
            }
        )
        guard try autoreleasepool(invoking: condition) else {
            throw SettledWithoutResult(what: what())
        }
    }

    /// Hands on the fake's answers until the app settles, then checks
    /// `condition` once. Throws `Unsettled` naming `what` when `seconds` pass
    /// after the last answer, or the app asks for more answers than a wait
    /// takes (`FakeSettling.Limit`). `clock` times each answer. `libraryChange`
    /// names the open, close or reset of a library that the app runs, nil while
    /// it runs none.
    @MainActor
    static func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        window: NSWindow,
        fake lineOfAnswers: OwedAnswers,
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true },
        waitForWindow: (
            @MainActor (ContinuousClock.Instant) async throws -> Void
        )? = nil,
        libraryChange: (@MainActor () -> String?)? = nil,
        clock: @MainActor () -> ContinuousClock.Instant = { .now }
    ) async throws {
        var limit = FakeSettling.Limit(
            .seconds(seconds),
            for: lineOfAnswers,
            began: clock()
        )
        // When the wait gives up, on the computer's clock, on which its waits
        // sleep.
        func deadline() -> ContinuousClock.Instant {
            let now = clock()
            return .now.advanced(by: now.duration(to: limit.current(at: now)))
        }
        do {
            try await waitForSettlement(
                what,
                window: window,
                before: { deadline() },
                source: (file, line),
                reading: {
                    try await waitForWindow?(deadline())
                    // A library change may wait on the fake's answers, so the
                    // wait hands them on first and reads the change once the
                    // fake owes nothing.
                    if let unsettled = try FakeSettling.unsettled(
                        line: lineOfAnswers,
                        windowWork: Settled.windowWork(window)
                    ) {
                        return unsettled
                    }
                    return libraryChange?()
                }
            )
        }
        catch let unsettled as Unsettled {
            throw Unsettled(
                what: unsettled.what,
                busy: limit.atTheEnd(unsettled.busy)
            )
        }
        guard try autoreleasepool(invoking: condition) else {
            throw SettledWithoutResult(
                what: what(),
                waitingInFake: (
                    lineOfAnswers.waitingCalls,
                    lineOfAnswers.waitingReads
                )
            )
        }
    }

    /// Hands on the answers that the fake owes one at a time, each at an idle
    /// of the main run loop, until it owes none, the app waits for none and
    /// `condition` holds: for a wait that a window's settling cannot end.
    /// Throws `Unsettled` naming the caller's line when the wait gives up
    /// (`FakeSettling.Limit`).
    @MainActor
    static func untilAnswered(
        fake lineOfAnswers: OwedAnswers,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool
    ) async throws {
        var limit = FakeSettling.Limit(.seconds(5), for: lineOfAnswers)
        var busy: String?
        do {
            while true {
                let done = try autoreleasepool {
                    busy = try FakeSettling.unsettled(
                        line: lineOfAnswers,
                        windowWork: nil
                    )
                    return try busy == nil && condition()
                }
                if done { return }
                try await nextIdle(
                    before: limit.current(),
                    file: file,
                    line: line
                )
            }
        }
        catch is TimedOut {
            throw Unsettled(
                what: "the answers at \(file):\(line)",
                busy: limit.atTheEnd(
                    busy ?? "the wait's condition did not hold"
                )
            )
        }
    }

    /// Returns once the app has taken what the fake handed on and stands
    /// still, without handing on anything else the fake owes, so that a test
    /// reads what the app shows between two answers.
    @MainActor
    static func untilTaken(
        window: NSWindow,
        fake lineOfAnswers: OwedAnswers,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        let what = { "the app to take the answer" }
        let end = ContinuousClock.now.advanced(by: .seconds(5))
        try await waitForSettlement(
            what,
            window: window,
            before: { end },
            source: (file, line),
            reading: {
                FakeSettling.pendingWork(
                    line: lineOfAnswers,
                    windowWork: Settled.windowWork(window)
                )
            }
        )
    }

    private struct GivesNoFrames: Error {}

    /// A window gets display frames while it is visible, has a screen and is
    /// not empty. The check throws `GivesNoFrames` once it does not.
    @MainActor
    private static func givingFrames(_ window: NSWindow) -> Requirement {
        Requirement(
            notices: [
                Notice(NSWindow.didChangeScreenNotification, of: window),
                Notice(NSWindow.didResizeNotification, of: window),
                // Not the occlusion state: ordering out a window that nobody
                // saw, such as a covered one, changes none of it.
                Notice(changesOf: \.isVisible, on: window),
            ]
        ) {
            guard window.isVisible, window.screen != nil, !window.frame.isEmpty
            else { throw GivesNoFrames() }
        }
    }

    @MainActor
    private static func waitForSettlement(
        _ what: () -> String,
        window: NSWindow,
        before end: @MainActor () -> ContinuousClock.Instant,
        source: (file: StaticString, line: UInt),
        reading: @MainActor () async throws -> String?
    ) async throws {
        var busy: String?
        var step = "an idle of the main run loop"
        do {
            while true {
                if let view = window.contentView {
                    step = "a frame of the window's display"
                    do {
                        try await frames(
                            1,
                            of: view,
                            requiring: givingFrames(window),
                            by: end(),
                            file: source.file,
                            line: source.line
                        )
                    }
                    catch is GivesNoFrames {}
                }
                step = "an idle of the main run loop"
                try await nextIdle(
                    before: end(),
                    file: source.file,
                    line: source.line
                )
                step = "the window's sheet to take the keys"
                guard let running = try await reading() else { return }
                busy = running
            }
        }
        catch is TimedOut {
            throw Unsettled(
                what: what(),
                busy:
                    "\(busy ?? "the wait had yet to read the app"), and it waited for \(step)"
            )
        }
    }
}

extension Wait.Notice {
    /// The moment `deadline` comes.
    init(deadline: ContinuousClock.Instant) {
        self.init { fire in
            let timer = Task {
                do {
                    try await Task.sleep(until: deadline, clock: .continuous)
                    fire()
                }
                catch {}
            }
            return Wait.Listener { timer.cancel() }
        }
    }
}
