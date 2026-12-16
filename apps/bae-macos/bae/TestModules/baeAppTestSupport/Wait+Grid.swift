import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation

@testable import ShotsHarness

extension Wait {
    /// What a grid test waited for did not happen within its limit.
    struct Overdue: Error, CustomStringConvertible {
        let what: String
        let seconds: Double

        var description: String {
            "waited \(seconds) s for \(what)"
        }
    }

    /// Return once `condition` holds, as `until(notices:_:)` does, or throw
    /// `Overdue` naming `what` when `seconds` have passed first: an event
    /// the app announces comes within the longest spring and a margin, so a
    /// test whose event does not come fails after that and says what it
    /// waited for, in place of waiting out the hang guard.
    @MainActor
    static func until(
        _ what: @autoclosure () -> String,
        within seconds: Double = 5,
        _ condition: @MainActor () -> Bool
    ) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        try await until(notices: [Notice(deadline: deadline)]) {
            if condition() { return true }
            if ContinuousClock.now >= deadline {
                throw Overdue(what: what(), seconds: seconds)
            }
            return false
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

    private struct SettledWithoutResult: Error, CustomStringConvertible {
        let what: String

        var description: String {
            "The app settled before \(what)."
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
    /// then.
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
        try await waitForSettlement(
            what,
            window: window,
            before: ContinuousClock.now.advanced(by: .seconds(seconds)),
            source: (file, line)
        ) {
            if let running = Settled.unsettled(window: window, core: core) {
                // Each held answer takes its turn once the window and core
                // have finished the work they can do before releasing it.
                if Settled.windowWork(window) == nil,
                    core?.coreWorks ?? 0 == 0,
                    core?.undeliveredChanges ?? 0 == 0
                {
                    core?.requiredHeldAnswers.release()
                }
                return running
            }
            if try autoreleasepool(invoking: condition) { return nil }
            return "the app had settled, and the condition did not hold"
        }
    }

    /// Hands on the fake's answers until the app settles, then checks
    /// `condition` once.
    @MainActor
    static func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        window: NSWindow,
        fake lineOfAnswers: OwedAnswers,
        before end: ContinuousClock.Instant = ContinuousClock.now.advanced(
            by: .seconds(5)
        ),
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        try await waitForSettlement(
            what,
            window: window,
            before: end,
            source: (file, line)
        ) {
            FakeSettling.unsettled(
                line: lineOfAnswers,
                windowWork: Settled.windowWork(window)
            )
        }
        guard try autoreleasepool(invoking: condition) else {
            throw SettledWithoutResult(what: what())
        }
    }

    @MainActor
    private static func waitForSettlement(
        _ what: () -> String,
        window: NSWindow,
        before end: ContinuousClock.Instant,
        source: (file: StaticString, line: UInt),
        reading: @MainActor () throws -> String?
    ) async throws {
        var busy = "the wait had yet to read the app"
        do {
            while true {
                if let view = window.contentView {
                    try await frames(
                        1,
                        of: view,
                        by: end,
                        file: source.file,
                        line: source.line
                    )
                }
                try await nextIdle(
                    before: end,
                    file: source.file,
                    line: source.line
                )
                guard let running = try reading() else { return }
                busy = running
            }
        }
        catch is TimedOut {
            throw Unsettled(what: what(), busy: busy)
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
