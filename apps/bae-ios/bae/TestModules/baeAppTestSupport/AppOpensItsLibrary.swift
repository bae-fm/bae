import HostForeground
import UIKit
import XCTest

@testable import IosApp
@testable import ShotsHarness

/// Readies the started bae for the run as the test bundle loads: it turns
/// UIKit's animations off, on a Mac it moves the app's window onto the run's
/// virtual display (`MacTestDisplay`), so the run never shows on the person's
/// displays, and it waits, before the run's first test begins, for bae to open its
/// library, which writes the fixture's albums, playlists and playing album
/// and takes seconds that the first test would spend otherwise, against the
/// minute every test has. The test bundle names this class as its principal class
/// (`INFOPLIST_KEY_NSPrincipalClass` in project.yml), so XCTest creates it as
/// the bundle loads.
@objc(AppOpensItsLibrary)
final class AppOpensItsLibrary: NSObject, XCTestObservation {
    /// How long the app has to open its library.
    private static let seconds = 60.0

    override init() {
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    /// A flag the app's change of screen and the deadline set on the main
    /// queue, which wakes the run loop that waits on it.
    private final class Wake: @unchecked Sendable {
        var woken = false
    }

    func testBundleWillStart(_ testBundle: Bundle) {
        MainActor.assumeIsolated {
            // A test checks what each interaction leaves on the screen, and a
            // tap waits for the push or the presentation before it to end
            // (`HostedScreen.tap`), so UIKit's animations would only add
            // their length to each step.
            UIView.setAnimationsEnabled(false)
            if ProcessInfo.processInfo.isiOSAppOnMac {
                do {
                    try MacTestDisplay.showTheAppsWindow(within: Self.seconds)
                    try HostForeground.register()
                }
                catch {
                    preconditionFailure("\(error)")
                }
            }
            let deadline = Wake()
            DispatchQueue.main.asyncAfter(deadline: .now() + Self.seconds) {
                deadline.woken = true
            }
            while !HostedApp.isLibraryOpen {
                // The holder is observable: wait for a change of its screen.
                let changed = Wake()
                withObservationTracking {
                    _ = HostedApp.isLibraryOpen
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
}
