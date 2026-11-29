import SwiftUI
import Testing
import UIKit

@testable import bae

@MainActor
struct LaunchViewTests {
    @Test
    func aFailedLaunchShowsTheStepItStoppedAtAndTheError() throws {
        let labels = try accessibilityLabels(
            of: LaunchView(launch: .failed(.startup, "The disk is full."))
        )
        #expect(labels.contains("Launch stopped at startup."))
        #expect(labels.contains("The disk is full."))
    }

    /// The labels of the accessibility elements of `view`, hosted in a window
    /// on the simulator's screen, in the order VoiceOver reads them.
    private func accessibilityLabels(of view: some View) throws -> [String] {
        let scene = try #require(
            UIApplication.shared.connectedScenes.first as? UIWindowScene
        )
        let window = UIWindow(windowScene: scene)
        let host = UIHostingController(rootView: view)
        window.rootViewController = host
        window.makeKeyAndVisible()
        defer { window.isHidden = true }
        host.view.layoutIfNeeded()
        return labels(under: host.view)
    }

    private func labels(under container: NSObject) -> [String] {
        let elements: [Any] =
            container.accessibilityElements
            ?? (0..<max(container.accessibilityElementCount(), 0))
            .compactMap { container.accessibilityElement(at: $0) }
        return elements.flatMap { element -> [String] in
            guard let object = element as? NSObject else { return [] }
            if object.isAccessibilityElement {
                return object.accessibilityLabel.map { [$0] } ?? []
            }
            return labels(under: object)
        }
    }
}
