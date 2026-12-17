import HostForeground
import Observation
import Synchronization
import UIKit
import XCTest

/// Readies the started bae for the run as the test bundle loads: it turns
/// UIKit's animations off, on a Mac it moves the app's window onto the run's
/// virtual display (`MacTestDisplay`), so the run never shows on the person's
/// displays. Fixture-backed runs wait for the app to open the library before
/// the first case. Fake interaction runs start on an empty app window.
@objc(HostedTestRun)
@MainActor
final class HostedTestRun: NSObject, XCTestObservation {
    /// How long the app has to open its library.
    private static let seconds = 60.0
    private nonisolated let foreground = Mutex<HostForeground?>(nil)

    override init() {
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    /// A flag the app's change of screen and the deadline set on the main
    /// queue, which wakes the run loop that waits on it.
    private final class Wake: @unchecked Sendable {
        var woken = false
    }

    nonisolated func testBundleWillStart(_ testBundle: Bundle) {
        MainActor.assumeIsolated {
            // A test checks what each interaction leaves on the screen, and a
            // tap waits for the push or the presentation before it to end
            // (`HostedScreen.tap`), so UIKit's animations would only add
            // their length to each step.
            UIView.setAnimationsEnabled(false)
            let session = HostForeground(
                address: ProcessInfo.processInfo.environment["BAE_FOREGROUND"]
            ) {
                if ProcessInfo.processInfo.isiOSAppOnMac {
                    try MacTestDisplay.showTheAppsWindow(within: Self.seconds)
                }
            }
            foreground.withLock { $0 = session }
            guard let holder = HostedApp.launchedSession else { return }
            let deadline = Wake()
            DispatchQueue.main.asyncAfter(deadline: .now() + Self.seconds) {
                deadline.woken = true
            }
            while !HostedApp.isLibraryOpen(holder) {
                // The holder is observable: wait for a change of its screen.
                let changed = Wake()
                withObservationTracking {
                    _ = HostedApp.isLibraryOpen(holder)
                } onChange: {
                    DispatchQueue.main.async { changed.woken = true }
                }
                while !changed.woken {
                    // A library that does not open leaves each test to fail
                    // in its own wait (`HostedApp.library`); the run's log
                    // says here how long this one waited.
                    guard !deadline.woken else {
                        NSLog("bae did not open its library in %d s", Int(Self.seconds))
                        return
                    }
                    RunLoop.current.run(mode: .default, before: .distantFuture)
                }
            }
        }
    }

    nonisolated func testCaseWillStart(_ testCase: XCTestCase) {
        (testCase as? HostedTestCase)?.installForeground(foreground.withLock { $0 })
    }

    nonisolated func testBundleDidFinish(_ testBundle: Bundle) {
        MainActor.assumeIsolated {
            foreground.withLock { $0 }?.finish()
        }
    }
}
