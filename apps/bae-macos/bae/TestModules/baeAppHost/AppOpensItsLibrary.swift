import AppKit
import XCTest

@testable import ShotsHarness
@testable import baeAppTestSupport

/// Waits, before the run's first test begins, for the app to open its
/// library, which writes the fixture's albums and import candidates and takes
/// seconds. The run's first test would spend that time otherwise, past the
/// limit that every window test has. The test bundle names this class as its
/// principal class (`principal_class` in the Bazel test target), so
/// XCTest creates it as the bundle loads. It also registers the app with the
/// test support (`AppHost.register`) and drops what the person does at the
/// Mac, as `AppHostRegistered` does for the other app-hosted bundles.
@objc(AppOpensItsLibrary)
final class AppOpensItsLibrary: NSObject, XCTestObservation {
    /// How long the app has to open its library.
    private static let seconds = 60.0

    /// The drop of the person's input, which lasts as long as the bundle's
    /// run.
    private let personInput: PersonInputDrop

    override init() {
        personInput = MainActor.assumeIsolated {
            AppHost.register()
            return IgnoresThePersonsInput.startDrop()
        }
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    /// A flag the app's change of state and the deadline set on the main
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
            while !RunningApp.host.libraryIsOpen {
                // The app's delegate is observable: wait for the change of
                // the state the check reads.
                let changed = Wake()
                withObservationTracking {
                    _ = RunningApp.host.libraryIsOpen
                } onChange: {
                    DispatchQueue.main.async { changed.woken = true }
                }
                while !changed.woken {
                    // A library that does not open leaves each test to fail
                    // with the app's log (`GridHost.core`); the run's own
                    // log says here how long it waited.
                    guard !deadline.woken else {
                        NSLog(
                            "the app did not open its library in %d s",
                            Int(Self.seconds)
                        )
                        return
                    }
                    RunLoop.current.run(mode: .default, before: .distantFuture)
                }
            }
        }
    }

    func testBundleDidFinish(_ testBundle: Bundle) {
        MainActor.assumeIsolated {
            AppHost.foregroundSession.finish()
        }
    }
}
