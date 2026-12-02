import AppKit
import BaeKit
import Observation
import SwiftUI
import Testing

@testable import bae

@Suite("Composer detail pane row virtualization")
struct ComposerDetailPaneVirtualizationTests {
    /// Core caps neither a composer's work count nor its credits, so opening a
    /// prolific composer must not mount — and must not start a cover load for
    /// — the work rows hundreds of slots below the viewport, nor read their
    /// pages.
    @MainActor
    @Test("only rows near the viewport ask for their cover")
    func loadsOnlyNearTheViewport() async throws {
        let recorder = CoverRequestRecorder()
        let imageStore = ImageStore(
            fetchLibraryImageBytes: { ref, _ in
                await recorder.record(ref.id)
                return nil
            }
        )
        let uiStore = UiStore()
        let backing = LibraryView.previewComposerBacking(uiStore: uiStore)
        let rows = PreviewData.manyComposerDetailRows(workCount: 5_000)
        await rows.loadInitial()
        let size = NSSize(width: 620, height: 720)
        try await SnapshotTestSupport.withHostedWindow(
            ComposerDetailPane(
                paneDetail: .composer(
                    PreviewData.composerDetail,
                    rows: rows,
                    work: nil
                )
            )
            .environment(backing.session)
            .environment(uiStore)
            .environment(imageStore)
            .environment(PlaybackStore()),
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // The mounted rows start their cover loads in tasks of their own.
            // Wait for the first to reach the store, then let the tree settle so
            // the rest of the mounted rows' loads land before they are counted.
            try await Wait.until { !recorder.requested.isEmpty }
            try await SnapshotTestSupport.settle(host)

            // 720pt of ~56pt rows is about thirteen visible rows, and the lazy
            // stack prepares a modest buffer past the viewport. 100 leaves room
            // for that buffer while still failing a mount of the whole works list.
            #expect(!recorder.requested.isEmpty)
            #expect(recorder.requested.count < 100)
        }
    }

    /// Every library image the hosted pane's rows asked the store to load.
    @MainActor
    @Observable
    final class CoverRequestRecorder {
        private(set) var requested: Set<String> = []

        func record(_ imageId: String) {
            requested.insert(imageId)
        }
    }
}
