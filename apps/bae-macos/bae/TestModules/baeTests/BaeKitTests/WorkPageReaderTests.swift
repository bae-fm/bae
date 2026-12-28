import BaeKit
import BaeKitStore
import Combine
import FakeCore
import Observation
import Testing

@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeTestSupport

/// The five reads of a work's page, driven by the test.
private struct WorkFeeds: Sendable {
    let head = DetailFeed<BridgeWorkSummary>()
    let parts = DetailFeed<[BridgeWorkSummary]>()
    let releases = DetailFeed<[BridgeWorkReleaseSummary]>()
    let tracks = DetailFeed<[BridgeTrackRow]>()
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

    /// Answer every read for the work `id`.
    func emit(id: String) {
        emitAllButTracks(id: id)
        tracks.emit(id: id, value: [])
    }

    /// Answer every read but the recordings' for the work `id`.
    func emitAllButTracks(id: String) {
        head.emit(
            id: id,
            value: BridgeWorkSummary(
                workId: id,
                title: "Title of \(id)",
                composerNames: "Composer Name",
                representativeCover: nil
            )
        )
        parts.emit(id: id, value: [])
        releases.emit(id: id, value: [])
        sections.emit(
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
            library: Library(workPageReads: feeds.reads),
            bugReporter: BugReports.recording()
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
    @Test("a failed read shows the page beside the failure once all answer")
    func aFailureShowsTheAnsweredPage() async throws {
        let feeds = WorkFeeds()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads),
            bugReporter: BugReports.recording()
        )

        reader.show("work-1")
        feeds.emitAllButTracks(id: "work-1")
        // The parts' read fails after its answer, before the recordings'
        // read answers.
        feeds.parts.emitError()
        try await Wait.until { reader.state.error != nil }
        feeds.tracks.emit(id: "work-1", value: [])

        try await Wait.until { reader.state.value != nil }
        #expect(reader.state.value?.work.workId == "work-1")
        #expect(reader.state.error != nil)
    }

    @MainActor
    @Test("a read that answers no value for a work shown is a reported bug")
    func aDependentReadWithNoValueIsReported() async throws {
        let feeds = WorkFeeds()
        let bugs = RecordingBugReporter()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads),
            bugReporter: BugReports(bugs)
        )
        var alerts: [DisplayError] = []
        let alerted = reader.readFailures.sink { alerts.append($0) }
        defer { alerted.cancel() }
        let logged = LogCapture()

        // The reads' tasks start here, so they log to the capture too.
        LogCapture.$current.withValue(logged) {
            reader.show("work-1")
        }
        feeds.emit(id: "work-1")
        try await Wait.until { reader.state.value != nil }
        feeds.tracks.emit(id: "work-1", value: nil)
        try await Wait.until { reader.state.error != nil }

        #expect(reader.state.value?.work.workId == "work-1")
        #expect(alerts == [reader.state.error])
        #expect(
            logged.lines.contains {
                $0.hasPrefix("error [WorkPageReader] ")
                    && $0.contains("dependent read")
            },
            "\(logged.lines)"
        )
        #expect(bugs.operations == ["Read a work's page"])
        #expect(
            bugs.details == ["A dependent read returned no value for a work"]
        )
    }

    @MainActor
    @Test(
        "a page shown again after it closed shows its last answers at once"
    )
    func reopeningShowsTheLastAnswers() async throws {
        let feeds = WorkFeeds()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads),
            bugReporter: BugReports.recording()
        )

        reader.show("work-1")
        feeds.emit(id: "work-1")
        try await Wait.until { reader.state.value != nil }

        // Both apps close the reads when a page goes under another one, and
        // show the work again on Back.
        reader.close()
        let changed = Changed()
        observeState(of: reader, into: changed)
        reader.show("work-1")
        #expect(reader.state.value?.work.workId == "work-1")
        #expect(!changed.value)
    }

    @MainActor
    @Test("a work shown again after its page closed shows no failure")
    func reopeningForgetsTheFailure() async throws {
        let feeds = WorkFeeds()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads),
            bugReporter: BugReports.recording()
        )

        reader.show("work-1")
        feeds.emitAllButTracks(id: "work-1")
        feeds.parts.emitError()
        try await Wait.until { reader.state.error != nil }
        feeds.tracks.emit(id: "work-1", value: [])
        try await Wait.until { reader.state.value != nil }

        reader.close()
        reader.show("work-1")
        #expect(reader.state.error == nil)
        #expect(reader.state.value?.work.workId == "work-1")
    }

    @MainActor
    @Test("a reader's first show leaves its empty state unchanged")
    func firstShowChangesNothing() {
        let feeds = WorkFeeds()
        let reader = WorkPageReader(
            library: Library(workPageReads: feeds.reads),
            bugReporter: BugReports.recording()
        )
        let changed = Changed()
        observeState(of: reader, into: changed)

        reader.show("work-1")
        #expect(!changed.value)
    }
}

/// Whether an observed value changed.
@MainActor
private final class Changed {
    var value = false
}

/// Set `changed` when the reader's state next changes.
@MainActor
private func observeState(of reader: WorkPageReader, into changed: Changed) {
    withObservationTracking {
        _ = reader.state
    } onChange: {
        MainActor.assumeIsolated { changed.value = true }
    }
}
