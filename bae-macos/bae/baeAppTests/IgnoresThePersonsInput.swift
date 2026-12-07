import AppKit

/// Drops what the person does at the Mac while an app-hosted test bundle
/// runs (`PersonInput`): a test's window is key and the app active, so the
/// person's typing and clicks would otherwise reach the window or the app's
/// menu. The bundles of the `appTests` template name this class as their
/// principal class (`INFOPLIST_KEY_NSPrincipalClass` in project.yml), so
/// XCTest creates it as the bundle loads; baeAppTests' principal class,
/// `AppOpensItsLibrary`, does the same.
@objc(IgnoresThePersonsInput)
final class IgnoresThePersonsInput: NSObject {
    override init() {
        super.init()
        MainActor.assumeIsolated { PersonInput.ignore() }
    }
}
