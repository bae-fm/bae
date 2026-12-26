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
                noteUncoveredContent()
                let windowWork =
                    isTransitioning
                    ? "a view controller is in transition"
                    : Settled.windowWork(shownWindows, pending: pendingWork)
                // A library change can need the next answer to finish.
                // Check it after giving the fake a chance to answer.
                let running =
                    handingOnAnswers
                    ? try FakeSettling.unsettled(line: fake, windowWork: windowWork)
                        ?? pendingWork.unfinishedActions
                        ?? libraryChange?()
                    : FakeSettling.pendingWork(line: fake, windowWork: windowWork)
                if let running {
                    busy = running
                    continue
                }
                checkCoveredReads(file: file, line: line)
                if uncountedAsShown == nil {
                    uncountedAsShown = fake.uncountedCalls.all.count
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

    /// Fails the test when a view ran its body more often than it has
    /// instances, in what `work` counted.
    func expectNoBodyRanAgain(file: StaticString = #filePath, line: UInt = #line) {
        for (view, counts) in work.allWork.sorted(by: { $0.key < $1.key }) {
            XCTAssertLessThanOrEqual(
                counts.bodies,
                counts.instances,
                "\(view) ran a body again",
                file: file,
                line: line
            )
        }
    }

    /// Waits for the fake to receive the call named `name`, then returns what
    /// `drawn` reads at each of the fake's answers
    /// (`FakeSettling.drawnAtEachAnswer`).
    func drawnAtEachStep<Value>(
        after name: String,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ drawn: @MainActor () -> Value
    ) async throws -> [Value] {
        guard let fake else { throw FakeCoreRequired() }
        try await wait(for: "core to receive \(name)", file: file, line: line) {
            fake.calls.all.contains { $0.name == name }
        }
        return try await FakeSettling.drawnAtEachAnswer(
            line: fake,
            taken: {
                try await untilSettled(
                    "the app to take an answer",
                    file: file,
                    line: line,
                    handingOnAnswers: false
                )
            },
            drawn: drawn
        )
    }

    /// How many times the screen's views named `view` ran their bodies
    /// at the first settled reading.
    func settledBodies(
        of view: String,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws -> Int {
        try await untilSettled("the work of \(view) to settle", file: file, line: line)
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
        guard let root = window.rootViewController else { return false }
        return controllers(under: root, presented: true)
            .contains {
                $0.transitionCoordinator != nil || $0.isBeingPresented || $0.isBeingDismissed
            }
    }

    /// `root` and the view controllers it contains, a container before its
    /// children, and those they present when `presented`.
    func controllers(under root: UIViewController, presented: Bool) -> [UIViewController] {
        let shown = presented ? [root.presentedViewController].compactMap { $0 } : []
        return [root]
            + (root.children + shown).flatMap { controllers(under: $0, presented: presented) }
    }

    /// Waits for setup to settle, then counts the views' work while `body`
    /// performs the interaction. `body` waits for the interaction to settle
    /// before it returns.
    func counting<Result>(
        _ interaction: String,
        setupIsSettled: Bool = false,
        _ body: () async throws -> Result
    ) async throws -> Result {
        if !setupIsSettled {
            try await untilSettled("the screen to settle before \(interaction)")
        }
        noteScreen()
        covered.counting = true
        defer { covered.counting = false }
        work.startInteraction()
        return try await body()
    }

    /// The windows over the app's own that this screen shows, its menus'
    /// and sheets' included.
    private var shownWindows: [UIWindow] {
        (window.windowScene?.windows ?? [window])
            .filter { !$0.isHidden && $0.windowLevel >= window.windowLevel }
    }

}
