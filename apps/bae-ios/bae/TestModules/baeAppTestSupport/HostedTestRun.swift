import HostForeground
import Synchronization
import UIKit
import XCTest

/// Readies the started bae for the run as the test bundle loads: it turns
/// UIKit's animations off, it keeps the keyboard off the screen
/// (`HostedKeyboard`), on a Mac it moves the app's window onto the run's
/// virtual display (`MacTestDisplay`), so the run never shows on the person's
/// displays, and it ends the run when no test could find a control
/// (`AppAccessibility`).
@objc(HostedTestRun)
@MainActor
final class HostedTestRun: NSObject, XCTestObservation {
    /// How long the host may take to move the window to the test display.
    private static let seconds = 60.0
    private nonisolated let foreground = Mutex<HostForeground?>(nil)

    override init() {
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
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
                try HostedKeyboard.keepOffScreen()
                if ProcessInfo.processInfo.isiOSAppOnMac {
                    try MacTestDisplay.showTheAppsWindow(within: Self.seconds)
                    try AppAccessibility.requireElements()
                }
            }
            foreground.withLock { $0 = session }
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
