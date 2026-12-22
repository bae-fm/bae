import SwiftUI
import UIKit

@testable import ShotsHarness

/// The accessibility elements that SwiftUI gives the app's views, which the
/// hosted tests read. SwiftUI makes them only in an app that starts with
/// macOS's `ApplicationAccessibilityEnabled` setting on, which the run's launch
/// argument turns on for this app (bazel/ios/mac-runner-header.sh).
@MainActor
enum AppAccessibility {
    struct Off: Error, CustomStringConvertible {
        var description: String {
            "SwiftUI gives this app's views no accessibility elements, so no hosted test can "
                + "find a control: the app started with com.apple.Accessibility's "
                + "ApplicationAccessibilityEnabled off."
        }
    }

    /// Throws `Off` when SwiftUI gives a text on the screen no element.
    static func requireElements() throws {
        guard
            let scene = UIApplication.shared.connectedScenes
                .compactMap({ $0 as? UIWindowScene }).first
        else {
            preconditionFailure("the started bae has a window scene")
        }
        let window = UIWindow(windowScene: scene)
        window.rootViewController = UIHostingController(rootView: Text(verbatim: "bae"))
        window.isHidden = false
        defer { window.isHidden = true }
        window.layoutIfNeeded()
        guard try !ShotVoiceOver.reached(below: window).isEmpty else { throw Off() }
    }
}
