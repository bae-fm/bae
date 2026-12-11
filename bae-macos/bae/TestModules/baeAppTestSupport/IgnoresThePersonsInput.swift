import AppKit

@testable import ShotsHarness

/// Drops what the person does at the Mac while an app-hosted test bundle
/// runs (`PersonInputDrop`): a test's window is key and the app active, so the
/// person's typing and clicks would otherwise reach the window or the app's
/// menu. The bundles of the `appTests` template name this class as their
/// principal class (`INFOPLIST_KEY_NSPrincipalClass` in project.yml), so
/// XCTest creates it as the bundle loads; baeAppTests' principal class,
/// `AppOpensItsLibrary`, does the same.
@objc(IgnoresThePersonsInput)
final class IgnoresThePersonsInput: NSObject {
    /// The drop, which lasts as long as the bundle's run.
    private let personInput: PersonInputDrop

    override init() {
        personInput = MainActor.assumeIsolated { Self.startDrop() }
        super.init()
    }

    /// The bundle's drop of the person's input. A run whose drop fails to
    /// start stops before its first test, since the person's typing could
    /// change any test's window.
    @MainActor
    static func startDrop() -> PersonInputDrop {
        do { return try PersonInputDrop() }
        catch { preconditionFailure("\(error)") }
    }
}
