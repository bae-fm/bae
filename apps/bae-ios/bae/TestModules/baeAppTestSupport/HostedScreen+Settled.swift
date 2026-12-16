import BaeKit
import BaeKitServices
import FakeCore
import UIKit
import XCTest

@testable import IosApp
@testable import IosServices
@testable import ShotsHarness

extension HostedScreen {
    private struct SettleTimedOut: Error, CustomStringConvertible {
        let description: String
    }

    /// Returns at the first settled reading or reports the work in progress
    /// when the deadline passed. The caller checks what the interaction did.
    ///
    /// The wait reads the app after each display frame, at the next idle of
    /// the main run loop: a Core Animation animation runs, and core hands a
    /// change to its reads, off the main thread, with nothing that wakes the
    /// main run loop, so a frame wakes it. A fake call can return before its
    /// caller resumes on the main actor. The frame and idle give that caller
    /// its turn, and scheduled reads count from the view's body. The wait
    /// takes two quiet readings at the same layout turn between fake answers.
    func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        file: StaticString = #filePath,
        line: UInt = #line,
        handingOnAnswers: Bool = true
    ) async throws {
        let seconds = 5
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        var busy = "the test was waiting for its first reading"
        var quietTurn: Int?
        do {
            while ContinuousClock.now < end {
                await DisplayFrames.wait()
                try await Wait.nextIdle(before: end, file: file, line: line)
                if let running = unsettledReading {
                    quietTurn = nil
                    busy = running
                    continue
                }
                if let fake {
                    guard quietTurn == work.layoutTurns else {
                        quietTurn = work.layoutTurns
                        busy = "the wait has one quiet reading"
                        continue
                    }
                    if handingOnAnswers, fake.handOnNext() {
                        quietTurn = nil
                        busy = "the fake handed on an answer"
                        continue
                    }
                }
                return
            }
        }
        catch is Wait.TimedOut {}
        let failure = SettleTimedOut(
            description: "The test waited \(seconds) seconds for \(what()). At the end, \(busy)."
        )
        XCTFail(failure.description, file: file, line: line)
        throw failure
    }

    /// Waits for the app to settle, then fails when `shown` does not hold:
    /// what the interaction was to show is on screen once the app has settled.
    func untilSettled(
        _ what: String,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ shown: () -> Bool
    ) async throws {
        try await untilSettled(what, file: file, line: line)
        XCTAssertTrue(shown(), "After settling, \(what) did not show.", file: file, line: line)
    }

    /// How many times the screen's views named `view` (`ViewWorkCounter`)
    /// ran their bodies, once no push, pop or presentation runs and the
    /// count reads the same at two idles of the main run loop in a row: the
    /// runs that what came before started have all come.
    func settledBodies(
        of view: String,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws -> Int {
        try await wait(for: "the screen's transitions to end", file: file, line: line) {
            !isTransitioning
        }
        try await Wait.untilSteady(file: file, line: line) {
            self.work.work(of: view)?.bodies
        }
        return try XCTUnwrap(
            work.work(of: view),
            "no view named \(view) ran its body in the window",
            file: file,
            line: line
        )
        .bodies
    }

    /// Whether a view controller of the window runs a push, a pop or a
    /// presentation.
    var isTransitioning: Bool {
        var pending = [window.rootViewController].compactMap { $0 }
        while let controller = pending.popLast() {
            if controller.transitionCoordinator != nil || controller.isBeingPresented
                || controller.isBeingDismissed
            {
                return true
            }
            pending.append(contentsOf: controller.children)
            if let presented = controller.presentedViewController {
                pending.append(presented)
            }
        }
        return false
    }

    /// What keeps the app from settling now. On the fake core, the windows'
    /// work and the fake's answers in flight. The started library adds core's counts.
    private var unsettledReading: String? {
        if isTransitioning { return "a view controller is in transition" }
        if let fake {
            return FakeSettling.pendingWork(
                line: fake,
                windowWork: Settled.windowWork(shownWindows)
            )
        }
        return Settled.unsettled(windows: shownWindows, core: core)
    }

    /// Waits for setup to settle, then counts the views' work while `body`
    /// performs the interaction. Fails if the app loses activation during
    /// the count. `body` waits for the interaction to settle before it returns.
    func counting<Result>(
        _ interaction: String,
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await ActivationLoss.waitUntilActive()
        try await untilSettled("the screen to settle before \(interaction)")
        return try await FakeCountedInteraction.run(
            interaction,
            watching: { try await ActivationLoss.whenActive() },
            start: { work.startInteraction() },
            body
        )
    }

    /// The windows over the app's own that this screen shows, its menus'
    /// and sheets' included.
    private var shownWindows: [UIWindow] {
        (window.windowScene?.windows ?? [window])
            .filter { !$0.isHidden && $0.windowLevel >= window.windowLevel }
    }

    /// The open library's service, nil where the screen reads fixtures.
    private var core: IosServices.AppService? {
        if case .libraryOpen(let service) = HostedApp.holder.screen {
            return service
        }
        return nil
    }
}
