import AppKit
import ApplicationServices

/// Has SwiftUI build the app's accessibility elements before the bundle's
/// first test. SwiftUI builds a window's elements only after an assistive
/// client first asks the app for one, and keeps building them for each
/// window from then on. Without this request, the first test that reads the
/// tree turns them on in the middle of the run: an earlier test finds no
/// element to press, and the request's own work lands in whichever count
/// runs at the time. The test bundles' principal classes make the request as
/// the bundle starts.
enum AccessibilityElements {
    @MainActor
    static func turnOn() {
        var role: CFTypeRef?
        let result = AXUIElementCopyAttributeValue(
            AXUIElementCreateApplication(getpid()),
            kAXRoleAttribute as CFString,
            &role
        )
        guard result == .success else {
            preconditionFailure(
                "The accessibility API refused the app's role (AXError \(result.rawValue)), so SwiftUI builds no accessibility elements for the tests to read."
            )
        }
    }
}
