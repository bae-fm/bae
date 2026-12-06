import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The person drags the window's edge while the lightbox shows a picture. The
/// stage reads its size in its own layout, so no step of the drag builds the
/// stage again, and the picture is read once, at the size the stage had when
/// it loaded.
@MainActor
@Suite("A live resize of the window under the lightbox")
struct MacLightboxResizeTests {
    private static let size = NSSize(width: 1_000, height: 760)

    @Test("Resizing the window builds the lightbox's stage no more often")
    func resizeBuildsNoStage() async throws {
        let tests = CoverLightboxTests()
        let front = tests.remote("Front")
        let back = tests.remote("Back")
        let bytes = try Data(
            contentsOf: URL(
                fileURLWithPath: PreviewData.previewArtPath("Lightbox fixture")
            )
        )
        let reads = Reads()
        let images = tests.imageStore(serving: bytes, recording: reads)
        let recorder = try MotionRecorder(
            folder: FileManager.default.temporaryDirectory
                .appendingPathComponent(UUID().uuidString, isDirectory: true)
        )
        let load = LightboxImageLoad()
        let view = MacLightbox(
            place: LightboxPlace(
                items: [front, back],
                current: front,
                neighbors: LightboxNeighbors(previous: back.id, next: back.id)
            ),
            load: load,
            onSelect: { _ in },
            onDismiss: {}
        )
        .environment(images)
        .environment(BugReports.recording())
        .environment(\.motionRecorder, recorder)
        try await SnapshotTestSupport.withHostedWindow(
            view,
            size: Self.size
        ) { window, host in
            try await Wait.until { load.ended(loading: front.image) }
            try await SnapshotTestSupport.settle(host)
            let stages = recorder.count(of: .lightboxStage)
            let read = reads.reads.count
            ResizeSteps.shrink(window)
            try await SnapshotTestSupport.settle(host)
            #expect(
                recorder.count(of: .lightboxStage) == stages,
                "the stage was built \(recorder.count(of: .lightboxStage) - stages) times in \(ResizeSteps.count) steps"
            )
            #expect(reads.reads.count == read, "the picture was read again")
        }
    }
}
