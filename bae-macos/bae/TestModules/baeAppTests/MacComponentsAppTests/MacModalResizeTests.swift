import AppKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the window's edge while a sheet is open. The modal's
/// layout asks the sheet's size at each size the window takes, so no step of
/// the drag builds the sheet's content again.
@MainActor
@Suite("A live resize of the window under a sheet")
struct MacModalResizeTests {
    private static let size = NSSize(width: 900, height: 700)

    /// A sheet 100 points smaller than the window each way.
    nonisolated private static func sheetSize(in window: CGSize) -> CGSize {
        CGSize(width: window.width - 100, height: window.height - 100)
    }

    @Test("Resizing the window builds the sheet's content no more often")
    func resizeBuildsNoContent() async throws {
        let builds = WorkCount()
        let sheet = SizeSink()
        let view = MacModal(
            onDismiss: {},
            size: { Self.sheetSize(in: $0) },
            content: {
                builds.counting(
                    Color.blue
                        .onGeometryChange(for: CGSize.self) {
                            $0.size
                        } action: {
                            sheet.size = $0
                        }
                )
            }
        )
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            #expect(sheet.size == Self.sheetSize(in: Self.size))
            let before = builds.value
            try await HostedResize.narrow(window, steps: 30, stride: 10)
            try await HostedResize.shorten(window, steps: 30, stride: 4)
            try await SnapshotTestSupport.settle(host)
            #expect(
                builds.value == before,
                "the sheet's content was built \(builds.value - before) times in 60 steps"
            )
            #expect(
                sheet.size == Self.sheetSize(in: host.bounds.size),
                "the sheet is \(sheet.size) in a window of \(host.bounds.size)"
            )
        }
    }
}

/// The size a view took, which a test's view reports from its own geometry
/// without a SwiftUI update.
@MainActor
private final class SizeSink {
    var size: CGSize = .zero
}
