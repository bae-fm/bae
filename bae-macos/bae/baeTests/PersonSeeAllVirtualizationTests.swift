import AppKit
import BaeKit
import Observation
import SwiftUI
import Testing

@testable import bae

@Suite("Person page See all virtualization")
struct PersonSeeAllVirtualizationTests {
    /// Core caps neither a person's work count nor their credits, so opening
    /// the whole list of a prolific composer's works must not mount — and
    /// must not start a cover load for — the rows hundreds of slots below
    /// the viewport.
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
        let works = Self.manyWorks(5_000)
        let reads = PersonPageReads.fixed(
            head: BridgePersonHead(
                artistId: "composer-0",
                name: "Composer Name",
                picture: nil,
                alsoCreditedAs: nil,
                linked: [],
                unlinked: []
            ),
            sections: [
                BridgePersonSection(
                    kind: .works,
                    count: 5_000,
                    shown: 5,
                    showsSeeAll: true
                )
            ],
            works: works
        )
        let size = NSSize(width: 620, height: 720)
        try await SnapshotTestSupport.withHostedWindow(
            MacPersonSeeAll(
                seeAll: PersonSeeAll(
                    artistId: "composer-0",
                    personName: "Composer Name",
                    section: .works,
                    sectionTitle: "Works"
                )
            )
            .environment(BugReports.recording())
            .environment(reads)
            .environment(uiStore)
            .environment(imageStore),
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

    /// `count` work rows, each with a cover of its own, so a mounted row shows
    /// up as a distinct image request.
    private static func manyWorks(_ count: Int) -> [BridgeComposerDetailRow] {
        (0..<count)
            .map { (index: Int) -> BridgeComposerDetailRow in
                BridgeComposerDetailRow(
                    id: Int64(index),
                    heading: nil,
                    item: .work(
                        work: BridgeWorkSummary(
                            workId: "work-\(index)",
                            title: "Work Title \(index + 1)",
                            composerNames: "Composer Name",
                            linkedReleaseCount: 1,
                            representativeCover: BridgeImageRef(
                                id: "cover-\(index)",
                                version: "1",
                                imageType: .cover
                            )
                        ),
                        part: false
                    )
                )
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
