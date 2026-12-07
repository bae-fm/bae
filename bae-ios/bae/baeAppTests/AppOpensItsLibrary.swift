import Darwin
import XCTest

@testable import bae

/// Readies the started bae for the run as the test bundle loads: it turns on
/// the accessibility that the tests read the screens through, then waits,
/// before the run's first test begins, for bae to open its library, which
/// writes the fixture's albums, playlists and playing album and takes seconds
/// that the first test would spend otherwise, against the minute every test
/// has. The test bundle names this class as its principal class
/// (`INFOPLIST_KEY_NSPrincipalClass` in project.yml), so XCTest creates it as
/// the bundle loads.
@objc(AppOpensItsLibrary)
final class AppOpensItsLibrary: NSObject, XCTestObservation {
    /// How long the app has to open its library.
    private static let seconds = 60.0

    override init() {
        super.init()
        Self.turnOnAccessibility()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    /// SwiftUI builds a screen's accessibility elements only while an
    /// assistive technology or UI automation asks for them, and no XCUITest
    /// drives this run. libAccessibility's automation switch, which in-app
    /// test runners such as KIF and EarlGrey turn on, asks for them. The
    /// simulator's own copy of the library is under its root.
    private static func turnOnAccessibility() {
        guard let root = ProcessInfo.processInfo.environment["IPHONE_SIMULATOR_ROOT"] else {
            preconditionFailure("the tests run in the iOS simulator, which names its root")
        }
        guard let library = dlopen("\(root)/usr/lib/libAccessibility.dylib", RTLD_NOW),
            let symbol = dlsym(library, "_AXSSetAutomationEnabled")
        else {
            preconditionFailure("the simulator's libAccessibility has no automation switch")
        }
        typealias SetEnabled = @convention(c) (Int32) -> Void
        unsafeBitCast(symbol, to: SetEnabled.self)(1)
    }

    /// A flag the app's change of screen and the deadline set on the main
    /// queue, which wakes the run loop that waits on it.
    private final class Wake: @unchecked Sendable {
        var woken = false
    }

    func testBundleWillStart(_ testBundle: Bundle) {
        MainActor.assumeIsolated {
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
