import BaeKit
import BaeKitServices
import FakeCore
import UIKit
import XCTest

@testable import IosApp
@testable import IosServices
@testable import ShotsHarness

/// What a hosted test failed to wait for: the app did not settle in time.
struct Unsettled: Error, CustomStringConvertible {
    let what: String
    let seconds: Double
    let busy: String

    var description: String {
        "waited \(seconds) s for \(what); at the end, \(busy)"
    }
}

extension HostedScreen {
    /// The one wait for what an interaction did: returns once the app has
    /// settled (`Settled`) and `condition` holds, or fails naming `what` and
    /// what still ran when `seconds` have passed first.
    ///
    /// The wait reads the app after each display frame, at the next idle of
    /// the main run loop: a Core Animation animation runs, and core hands a
    /// change to its reads, off the main thread, with nothing that wakes the
    /// main run loop, so a frame wakes it. An idle can come with main-actor
    /// work still queued, so the app has settled once two readings in a row
    /// find nothing running, and `condition` is read then.
    func untilSettled(
        _ what: @autoclosure () -> String = "the app to settle",
        file: StaticString = #filePath,
        line: UInt = #line,
        _ condition: @MainActor () throws -> Bool = { true }
    ) async throws {
        let seconds = 5.0
        let end = ContinuousClock.now.advanced(by: .seconds(seconds))
        var calm = 0
        var busy = "the app had not been read"
        while true {
            if ContinuousClock.now >= end {
                let failure = Unsettled(what: what(), seconds: seconds, busy: busy)
                XCTFail("\(failure)", file: file, line: line)
                throw failure
            }
            await DisplayFrames.wait()
            try await Wait.nextIdle(before: end, file: file, line: line)
            window.layoutIfNeeded()
            if let running = unsettledReading {
                busy = running
                calm = 0
                continue
            }
            calm += 1
            guard calm >= 2 else { continue }
            if try autoreleasepool(invoking: condition) { return }
            busy = "the app had settled, and the condition did not hold"
        }
    }

    /// What keeps the app from settling now. On the fake core, the windows'
    /// work and the fake's own answers (`FakeSettling`), which hands on the
    /// next turn once the windows are quiet; on the started bae's library,
    /// the windows' work and core's counts.
    private var unsettledReading: String? {
        if let fake {
            return FakeSettling.unsettled(
                line: fake,
                windowWork: Settled.windowWork(shownWindows)
            )
        }
        return Settled.unsettled(windows: shownWindows, core: core)
    }

    /// Counts the interaction `body` performs: starts the screen's count of
    /// its views' work once the app is active, and fails when the app lost
    /// activation while `body` ran (spec 11.5). `body` waits for the app to
    /// settle before it returns.
    func counting<Result>(
        _ interaction: String,
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await FakeCountedInteraction.run(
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
