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
    /// The wait reads the app after each frame of the leased display, at the
    /// next idle of the main run loop: a Core Animation animation runs, and
    /// core hands a change to its reads, off the main thread, with nothing
    /// that wakes the main run loop, so a frame wakes it. The frames are the
    /// display's, which come whether or not `window` draws them, as a closed
    /// window draws none. Each hand-off and each read a view schedules is
    /// counted until it is done, so the app has settled once a reading finds
    /// nothing running, and `condition` is read then.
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
    /// `condition` once. Throws `Unsettled` naming `what` when `answerLimit`
    /// passes after the last answer, or the app asks for more than `mostAnswers`
    /// answers (`FakeSettling.Limit`). `clock` times each answer. `libraryChange`
    /// names the open, close or reset of a library that the app runs, nil while
    /// it runs none.
    @MainActor
    static func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        window: NSWindow,
        fake lineOfAnswers: OwedAnswers,
        within answerLimit: Duration = FakeSettling.Limit.answerDuration,
        mostAnswers: Int = FakeSettling.Limit.mostAnswers,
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
            answerLimit,
            for: lineOfAnswers,
            mostAnswers: mostAnswers,
            began: clock()
        )
        // When the wait gives up, on the computer's clock, on which its waits
        // sleep.
        func deadline() -> ContinuousClock.Instant {
            let now = clock()
            return .now.advanced(by: now.duration(to: limit.current(at: now)))
        }
        try await waitForSettlement(
            what,
            before: { deadline() },
            source: (file, line),
            reading: {
                try await waitForWindow?(deadline())
                // A library change may wait on the fake's answers, so the
                // wait hands them on first and reads the change once the
                // fake owes nothing.
                let running =
                    try FakeSettling.unsettled(
                        line: lineOfAnswers,
                        windowWork: Settled.windowWork(window)
                    ) ?? libraryChange?()
                if let running { limit.looked(found: running) }
                return running
            },
            atTheEnd: { _, awaited in limit.atTheEnd(waitingFor: awaited) }
        )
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
        var limit = FakeSettling.Limit(for: lineOfAnswers)
        while true {
            let end = limit.current()
            do {
                try await untilIdle(by: end, file: file, line: line) {
                    let busy = try FakeSettling.unsettled(
                        line: lineOfAnswers,
                        windowWork: nil
                    )
                    limit.looked(
                        found: busy ?? "the wait's condition did not hold"
                    )
                    // The limit counts an answer's time from the reading
                    // that handed it on, and ends at once past its most
                    // answers.
                    if limit.current() <= .now {
                        throw TimedOut(file: file, line: line)
                    }
                    return try busy == nil && condition()
                }
                return
            }
            catch is TimedOut {
                // An answer handed on since the wait began gives the app its
                // time again.
                guard limit.current() > end else {
                    throw Unsettled(
                        what: "the answers at \(file):\(line)",
                        busy: limit.atTheEnd(waitingFor: .idle)
                    )
                }
            }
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
        let end = ContinuousClock.now.advanced(
            by: FakeSettling.Limit.answerDuration
        )
        try await waitForSettlement(
            what,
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

    /// Return once the leased display, which each window of a Mac test shows
    /// on, has shown another frame.
    @MainActor
    private static func nextDisplayFrame(
        by deadline: ContinuousClock.Instant,
        file: StaticString,
        line: UInt
    ) async throws {
        var read = false
        try await until(
            atFramesOf: LeasedDisplay.screen(),
            by: deadline,
            file: file,
            line: line
        ) {
            // The first reading is the one at once, before any frame.
            defer { read = true }
            return read
        }
    }

    /// Waits for a frame and an idle before each `reading` of the app, until
    /// one finds nothing running. Throws `Unsettled` when `end` comes first,
    /// saying what `atTheEnd` makes of the last reading's finding and of what
    /// the wait then waited for.
    @MainActor
    private static func waitForSettlement(
        _ what: () -> String,
        before end: @MainActor () -> ContinuousClock.Instant,
        source: (file: StaticString, line: UInt),
        reading: @MainActor () async throws -> String?,
        atTheEnd: @MainActor (String?, FakeSettling.Awaited) -> String = {
            busy,
            awaited in
            "\(busy ?? "the wait had yet to read the app"), and it waited for \(awaited)"
        }
    ) async throws {
        var busy: String?
        var awaited = FakeSettling.Awaited.frame
        do {
            while true {
                awaited = .frame
                try await nextDisplayFrame(
                    by: end(),
                    file: source.file,
                    line: source.line
                )
                awaited = .idle
                try await nextIdle(
                    before: end(),
                    file: source.file,
                    line: source.line
                )
                awaited = .sheetKeys
                guard let running = try await reading() else { return }
                busy = running
            }
        }
        catch is TimedOut {
            throw Unsettled(what: what(), busy: atTheEnd(busy, awaited))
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
