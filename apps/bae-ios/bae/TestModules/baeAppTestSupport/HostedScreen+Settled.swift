import FakeCore
import UIKit
import XCTest

@testable import IosApp
@testable import ShotsHarness

extension HostedScreen {
    private struct FakeCoreRequired: Error, CustomStringConvertible {
        let description = "A hosted settle wait needs a fake core."
    }

    private struct SettleTimedOut: Error, CustomStringConvertible {
        let description: String
    }

    /// Returns at the first settled reading or reports the work in progress
    /// when the deadline passed. The caller checks what the interaction did.
    ///
    /// The wait reads the app after each display frame, at the next idle of
    /// the main run loop. The frame and idle give a caller that has taken a
    /// fake answer its turn on the main actor. Window work counts until its
    /// task or completion runs.
    func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        file: StaticString = #filePath,
        line: UInt = #line,
        handingOnAnswers: Bool = true
    ) async throws {
        guard let fake else { throw FakeCoreRequired() }
        let seconds = 5
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        var busy = "the test was waiting for its first reading"
        do {
            while ContinuousClock.now < end {
                await DisplayFrames.wait()
                try await Wait.nextIdle(before: end, file: file, line: line)
                try fake.checkForFailure()
                let windowWork =
                    isTransitioning
                    ? "a view controller is in transition"
                    : Settled.windowWork(shownWindows, pending: pendingWork)
                let running =
                    handingOnAnswers
                    ? try FakeSettling.unsettled(line: fake, windowWork: windowWork)
                        ?? pendingWork.unfinishedActions
                    : FakeSettling.pendingWork(line: fake, windowWork: windowWork)
                if let running {
                    busy = running
                    continue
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

    /// Waits for setup to settle, then counts the views' work while `body`
    /// performs the interaction. Fails if the app loses activation during
    /// the count. `body` waits for the interaction to settle before it returns.
    func counting<Result>(
        _ interaction: String,
        setupIsSettled: Bool = false,
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await ActivationLoss.waitUntilActive()
        if !setupIsSettled {
            try await untilSettled("the screen to settle before \(interaction)")
        }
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

}
