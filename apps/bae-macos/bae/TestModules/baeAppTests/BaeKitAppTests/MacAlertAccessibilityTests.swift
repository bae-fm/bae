import AppKit
import BaeKit
import BaeKitViews
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeTestSupport

/// VoiceOver reads a Mac alert, macOS's own, with its title, message and
/// buttons.
@MainActor
@Suite("Mac alert accessibility")
struct MacAlertAccessibilityTests {
    @Test(
        "the window's tree holds the alert's title, message and buttons",
        AppHost.foreground
    )
    func theAlertHoldsItsWords() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear
                .macAlert(isPresented: .constant(true)) {
                    (
                        MacAlertWords(
                            "Error",
                            message: "Something went wrong."
                        ),
                        [MacAlertButton("OK")]
                    )
                }
                // The alert shows at once, with no slide to read it during.
                .modalWindows(
                    ModalWindows(
                        animates: false,
                        bugReporter: BugReports.recording()
                    )
                ),
            size: NSSize(width: 300, height: 200)
        ) { window, _ in
            try await SnapshotTestSupport.untilSheet(on: window, attached: true)
            // macOS lists a sheet inside its parent window's tree, not as a
            // window of its own.
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the window under the alert"
            )
            let words = tree.nodes.compactMap { node -> String? in
                guard node.role == "AXStaticText",
                    case .text(let text) = node.value
                else { return nil }
                return text
            }
            #expect(words.contains("Error"), "\(words)")
            // The alert joins the message's last two words with a no-break
            // space, which VoiceOver reads as a space.
            #expect(words.contains("Something went\u{00a0}wrong."), "\(words)")
            #expect(
                tree.nodes.contains {
                    $0.role == "AXButton"
                        && ($0.title ?? $0.description) == "OK"
                },
                "the alert holds its OK button"
            )
        }
    }
}
