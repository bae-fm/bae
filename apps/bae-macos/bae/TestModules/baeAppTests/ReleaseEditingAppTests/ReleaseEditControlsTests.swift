import AppKit
import BaeKit
import BaeKitStore
import SwiftUI
import Testing

@testable import MacComponents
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
                measuring: nil,
                reading: nil,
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

    @Test("A save that measures audio and reads no file shows the ring alone")
    func measuringWithNothingToReadShowsTheRing() async throws {
        let shares = LatestStream<Double>.releaseSaveShares()
        try await SnapshotTestSupport.withHostedWindow(
            ReleaseEditControls(
                changed: true,
                isBusy: true,
                measuring: shares.source(for: "release"),
                reading: nil,
                onCancel: {},
                onSave: {}
            ),
            size: NSSize(width: 240, height: 60)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            #expect(
                host.firstDescendant(ofType: ProgressRingNSView.self) != nil
            )
        }
    }
}
