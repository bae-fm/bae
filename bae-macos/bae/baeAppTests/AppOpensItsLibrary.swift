import AppKit
import XCTest

@testable import bae

/// Waits, before the run's first test begins, for the app to open its
/// library, which writes the fixture's albums and import candidates and takes
/// seconds. The run's first test would spend that time otherwise, past the
/// limit that every window test has. The test bundle names this class as its
/// principal class (`INFOPLIST_KEY_NSPrincipalClass` in project.yml), so
/// XCTest creates it as the bundle loads.
@objc(AppOpensItsLibrary)
final class AppOpensItsLibrary: NSObject, XCTestObservation {
    override init() {
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    func testBundleWillStart(_ testBundle: Bundle) {
        MainActor.assumeIsolated {
            // A library that does not open leaves each test to fail with the
            // app's log (`GridHost.library`).
            let deadline = Date(timeIntervalSinceNow: 60)
            while Date() < deadline {
                if let delegate = NSApp.delegate as? AppDelegate,
                    case .home = delegate.screen,
                    delegate.appService != nil
                {
                    return
                }
                RunLoop.current.run(until: Date(timeIntervalSinceNow: 0.05))
            }
        }
    }
}
