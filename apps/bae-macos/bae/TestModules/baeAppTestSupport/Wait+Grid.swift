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
        let seconds: Double
        let busy: String

        var description: String {
            "waited \(seconds) s for \(what); at the end, \(busy)"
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
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        var busy = "the app had not been read"
        do {
            while true {
                if let view = window.contentView {
                    try await frames(
                        1,
                        of: view,
                        by: end,
                        file: file,
                        line: line
                    )
                }
                try await nextIdle(before: end, file: file, line: line)
                if let running = Settled.unsettled(window: window, core: core) {
                    busy = running
                    // Each held answer takes its turn once the window has
                    // nothing to lay out or animate and core has nothing
                    // left to hand its reads (`HeldAnswers`).
                    if Settled.windowWork(window) == nil,
                        core?.coreWorks ?? 0 == 0,
                        core?.undeliveredChanges ?? 0 == 0
                    {
                        core?.requiredHeldAnswers.release()
                    }
                    continue
                }
                if try autoreleasepool(invoking: condition) { return }
                busy = "the app had settled, and the condition did not hold"
            }
        }
        catch is TimedOut {
            throw Unsettled(what: what(), seconds: seconds, busy: busy)
        }
    }
}

extension Wait {
    /// The wait of a test over a fake core: returns once the app has settled
    /// and `condition` holds, as `untilSettled(_:window:core:within:file:line:_:)`
    /// does, and hands on the answers the fake owes one turn at a time
    /// (`FakeSettling`), each once the window has nothing to lay out or animate.
    /// Throws `Unsettled` naming `what` and what still ran when `seconds`
    /// have passed first.
    @MainActor
    static func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        window: NSWindow,
        fake line: OwedAnswers,
        within seconds: Double = 5,
        file: StaticString = #filePath,
        line sourceLine: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        var busy = "the app had not been read"
        do {
            while ContinuousClock.now < end {
                if let view = window.contentView {
                    try await frames(
                        1,
                        of: view,
                        by: end,
                        file: file,
                        line: sourceLine
                    )
                }
                try await nextIdle(before: end, file: file, line: sourceLine)
                if let running = FakeSettling.unsettled(
                    line: line,
                    windowWork: Settled.windowWork(window)
                ) {
                    busy = running
                    continue
                }
                if try autoreleasepool(invoking: condition) { return }
                busy = "the app had settled, and the condition did not hold"
            }
        }
        catch is TimedOut {}
        throw Unsettled(what: what(), seconds: seconds, busy: busy)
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
