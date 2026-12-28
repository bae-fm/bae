import AppKit
import SwiftUI
import Testing

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
struct ReleaseEditControlsTests {
    @Test("Cancel stays visible and disabled before any edit")
    func cancelStaysVisible() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            ReleaseEditControls(
                changed: false,
                isBusy: false,
                reading: nil,
                saveWaits: false,
                onStopSave: {},
                onCancel: {},
                onSave: {}
            ),
            size: NSSize(width: 240, height: 60)
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "Release editor actions"
            )
            let cancel = try #require(
                tree.nodes.first {
                    $0.role == "AXButton"
                        && ($0.title == "Cancel" || $0.description == "Cancel")
                }
            )
            #expect(!cancel.enabled)
        }
    }
}
