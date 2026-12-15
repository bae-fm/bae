import BaeKit
import BaeKitServices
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

/// The sync pass the test waited for did not end with the library synced.
struct SyncPassDidNotSync: Error, CustomStringConvertible {
    let outcome: String

    var description: String {
        "the sync pass came to \(outcome), and the test counts only after a pass that synced or where nothing syncs"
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
            if let running = Settled.unsettled(windows: shownWindows, core: core) {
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

    /// Returns once a sync pass has ended, or at once where sync isn't
    /// running and no pass follows, and the app shows that nothing syncs. It
    /// fails when the pass failed or waits out a cool-down, since its answers
    /// can still arrive. Opening a library starts a pass that nothing waits
    /// for, and the answers it sends the screens arrive during an interaction
    /// in some runs only, so a test that counts an interaction does this
    /// first (spec §11.5).
    func untilNothingSyncs() async throws {
        guard let core else { return }
        let outcome = try await core.syncPassForTesting()
        switch outcome {
        case .synced, .notSyncing:
            break
        case .failed, .coolingDown:
            let failure = SyncPassDidNotSync(outcome: "\(outcome)")
            XCTFail("\(failure)")
            throw failure
        }
        let activity = core.syncActivityStoreForTesting
        try await untilSettled("sync to show that nothing syncs") {
            activity.indicator?.moving == false && !activity.syncing
        }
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
