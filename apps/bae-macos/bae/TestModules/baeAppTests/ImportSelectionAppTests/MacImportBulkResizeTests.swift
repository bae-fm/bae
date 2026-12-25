import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ImportWindow
@testable import MacComponents
@testable import MacServices
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the window's edge while a selection of several folders
/// shows its card. The scroll view gives the card's room in its own layout,
/// so no step of the drag builds the card again, and the card stays at the
/// pane's middle.
@MainActor
@Suite("A live resize of the import pane under a bulk selection")
struct MacImportBulkResizeTests {
    private static let size = NSSize(width: 900, height: 900)

    @Test("Resizing the window builds the bulk card no more often")
    func resizeBuildsNoCard() async throws {
        let recorder = MotionRecorder()
        let view = MacImportBulk(
            onSelectDestination: { _ in },
            onPerform: { _ in }
        )
        .environment(PreviewData.selectedImportTabPair())
        .environment(
            PreviewData.connectedConfigStore(
                storage: PreviewData.previewStorage
            )
        )
        .motionRecorder(recorder)
        .environment(BugReports.recording())
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "MacImportBulk")
            try await HostedResize.narrow(window, steps: 30, stride: 10)
            try await HostedResize.shorten(window, steps: 30, stride: 4)
            try await SnapshotTestSupport.settle(host)
            let built =
                try recorder.viewWork.bodies(of: "MacImportBulk") - before
            #expect(
                built == 0,
                "the pane ran its body \(built) times in 60 steps"
            )
        }
    }
}
