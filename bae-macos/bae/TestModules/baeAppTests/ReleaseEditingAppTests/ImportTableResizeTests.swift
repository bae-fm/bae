import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the import pane's edge, so the track table's width
/// changes at each step. The table's columns read their width in their own
/// layout pass, so no step reruns a body: no track row draws its body again,
/// and the columns still follow the width.
@MainActor
@Suite("A live resize of the import track table")
struct ImportTableResizeTests {
    /// The name the window's counter counts a track row under.
    static let row = "MacImportTrackRow"

    @Test("Resizing the table's width draws no track row again")
    func resizeDrawsNoRowAgain() async throws {
        let release = PreviewData.releaseEdit(trackCount: 3)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release
        )
        let recorder = try MotionRecorder(
            folder: FileManager.default.temporaryDirectory
                .appendingPathComponent("table-resize-\(UUID().uuidString)")
        )
        let widest: CGFloat = 1_000
        let size = NSSize(width: widest, height: 900)
        try await AppHostedWindow.with(
            ScrollView {
                MacImportTable(
                    sides: release.draft.sides ?? [],
                    actions: Self.actions(session),
                    editingCommands: session.editingCommands
                )
            }
            .motionRecorder(recorder)
            .frame(
                maxWidth: .infinity,
                maxHeight: .infinity,
                alignment: .topLeading
            ),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let title = try #require(release.values.tracks.first?.title)
            let width = { () -> CGFloat in
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.stringValue == title }?
                    .frame.width ?? 0
            }
            let widthAtStart = width()
            // Fails when no track row has drawn its body.
            let rows = try recorder.viewWork.bodies(of: Self.row)
            let start = window.frame
            for step in 1...30 {
                window.setFrame(
                    CGRect(
                        x: start.minX,
                        y: start.minY,
                        width: start.width - CGFloat(10 * step),
                        height: start.height
                    ),
                    display: true
                )
                // A live resize shows each step before the next, so SwiftUI
                // runs what the step changed.
                try await SnapshotTestSupport.settle(host)
            }
            #expect(
                width() < widthAtStart,
                "the title column kept its width of \(widthAtStart)"
            )
            let more = try recorder.viewWork.bodies(of: Self.row) - rows
            #expect(
                more == 0,
                "track rows drew their bodies \(more) times more"
            )
        }
    }

    private static func actions(
        _ session: ReleaseMetadataEditSession
    ) -> ReleaseTrackTableActions {
        ReleaseTrackTableActions(
            sheetCaption: SheetCaptionActions(
                open: { _, _ in },
                place: { _, _ in },
                bind: { _, _, _ in }
            ),
            audition: TrackAuditionActions(
                preview: { _ in },
                stopPreview: {},
                playTrack: { _ in }
            ),
            editTrack: { await session.updateTrack($0) }
        )
    }
}
