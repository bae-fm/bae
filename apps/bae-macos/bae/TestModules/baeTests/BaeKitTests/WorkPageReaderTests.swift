import BaeKit
import BaeKitStore
import Testing

@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeTestSupport

/// The five reads of a work's page, driven by the test.
private struct WorkFeeds: Sendable {
    let head = DetailFeed<BridgeWorkSummary>()
    let parts = DetailFeed<[BridgeWorkSummary]>()
    let releases = DetailFeed<[BridgeWorkReleaseSummary]>()
    let tracks = DetailFeed<[BridgeListedTrack]>()
    let sections = DetailFeed<BridgeWorkSections>()

    var reads: WorkPageReads {
        WorkPageReads(
            head: { head.query() },
            parts: { parts.query() },
            releases: { releases.query() },
            tracks: { tracks.query() },
            sections: { sections.query() }
        )
    }

    /// Answer every read for the work `id`, on the reads opened `read`th:
    /// 0 for the first, 1 for those a page that closed opens again.
    func emit(read: Int = 0, id: String) {
        head.emit(
            read: read,
            id: id,
            value: BridgeWorkSummary(
                workId: id,
                title: "Title of \(id)",
                composerNames: "Composer Name",
                representativeCover: nil
            )
        )
        parts.emit(read: read, id: id, value: [])
        releases.emit(read: read, id: id, value: [])
        tracks.emit(read: read, id: id, value: [])
        sections.emit(
            read: read,
            id: id,
            value: BridgeWorkSections(
                childWorkCount: 0,
                releaseCount: 0,
                trackCount: 0
            )
        )
    }
}

@Suite("WorkPageReader")
struct WorkPageReaderTests {
    @MainActor
    @Test("showing another work drops the old page until the new one arrives")
    func switchingWorksDropsTheOldPage() async throws {
        let feeds = WorkFeeds()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads)
        )

        reader.show("work-1")
        feeds.emit(id: "work-1")
        try await Wait.until { reader.state.value != nil }

        reader.show("work-2")
        #expect(reader.state.value == nil)
        #expect(!reader.state.delivered)

        feeds.emit(id: "work-2")
        try await Wait.until { reader.state.value != nil }
        #expect(reader.state.value?.work.workId == "work-2")
    }

    @MainActor
    @Test(
        "a page that closed shows nothing and, opened again, waits for its reads"
    )
    func reopeningWaitsForTheReads() async throws {
        let feeds = WorkFeeds()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads)
        )

        reader.show("work-1")
        feeds.emit(id: "work-1")
        try await Wait.until { reader.state.value != nil }

        reader.close()
        #expect(reader.state.value == nil)
        #expect(!reader.state.delivered)

        reader.show("work-1")
        #expect(reader.state.value == nil)
        #expect(!reader.state.delivered)

        feeds.emit(read: 1, id: "work-1")
        try await Wait.until { reader.state.value != nil }
        #expect(reader.state.value?.work.workId == "work-1")
    }
}
