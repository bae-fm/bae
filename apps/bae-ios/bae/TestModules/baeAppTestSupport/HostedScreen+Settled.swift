import BaeKit
import BaeKitServices
import FakeCore
import UIKit
import XCTest

@testable import IosApp
@testable import IosServices
@testable import ShotsHarness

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
        do {
            try await FakeSettling.wait(
                what(),
                readings: 2,
                nextReading: { end in
                    await DisplayFrames.wait()
                    try await Wait.nextIdle(before: end, file: file, line: line)
                    window.layoutIfNeeded()
                },
                unsettled: { unsettledReading },
                until: condition
            )
        }
        catch let failure as SettleTimedOut {
            XCTFail("\(failure)", file: file, line: line)
            throw failure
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
