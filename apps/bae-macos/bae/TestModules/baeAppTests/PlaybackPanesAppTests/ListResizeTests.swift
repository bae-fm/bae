import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import Testing

@testable import LibraryBrowse
@testable import MacComponents
@testable import MacServices
@testable import PlaybackPanes
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The person drags the window's bottom edge while a list of rows is on
/// screen, in Browse or in History. The list sizes its window from its height
/// and its rows' height in the geometry action, so a step of the drag reruns
/// no body of the view that draws the list.
@MainActor
@Suite("A live resize of a list in height")
struct ListResizeTests {
    private static let size = NSSize(width: 360, height: 500)

    private func albums() async throws -> PaginatedList<BridgeAlbum> {
        let rows = (0..<200)
            .map {
                makeBridgeAlbum(
                    id: "row-\($0)",
                    title: "Row \($0)",
                    artistNames: "Artist",
                    primaryReleaseId: "rel-\($0)"
                )
            }
        let list = PaginatedList(
            queries: .fixed(rows, answers: UnansweredCount()),
            onError: { Issue.record("List failed: \($0)") }
        )
        await list.loadInitial()
        try await Wait.until { list.count != nil }
        return list
    }

    @Test("a step of the drag reruns no body of a browse list")
    func browseListBody() async throws {
        let list = try await albums()
        let recorder = MotionRecorder()
        try await SnapshotTestSupport.withHostedWindow(
            BrowseList(list: list) { index in
                Text("Row \(index)").frame(height: 30)
            }
            .environment(BugReports.recording())
            .motionRecorder(recorder)
            .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let before = try recorder.viewWork.bodies(of: "BrowseList")
            try await HostedResize.shorten(window, steps: 30, stride: 5)
            try await SnapshotTestSupport.settle(host)
            let reruns = try recorder.viewWork.bodies(of: "BrowseList") - before
            #expect(
                reruns == 0,
                "the list's body ran \(reruns) times for 30 steps"
            )
        }
        list.cancel()
    }

    @Test("a step of the drag reruns no body of History's plays")
    func historyPlaysBody() async throws {
        let member = FakeHistory.person("Member Name")
        let plays = Self.plays(by: member)
        let handle = FakeAppHandle(
            history: FakeHistory(plays: plays, people: [member])
        )
        let history = HistoryStore(
            library: Library(
                handle: handle,
                unanswered: nil,
                bugReporter: BugReports(RecordingBugReporter())
            ),
            onError: { Issue.record("History failed: \($0)") }
        )
        defer {
            history.cancel()
            handle.line.close()
        }
        let recorder = MotionRecorder()
        try await HostedInApp.hosting(
            MacHistoryPage()
                .environment(history)
                .environment(UiStore())
                .motionRecorder(recorder)
                .frame(maxWidth: .infinity, maxHeight: .infinity),
            size: Self.size
        ) { window, host in
            try await Wait.untilLaidOut(host) {
                try FakeSettling.unsettled(
                    line: handle.line,
                    windowWork: Settled.windowWork(window)
                ) == nil
                    && history.row(at: 0) != nil
            }
            let before = try recorder.viewWork.bodies(of: "HistoryPlays")
            try await HostedResize.shorten(window, steps: 30, stride: 5)
            try await SnapshotTestSupport.settle(host)
            let reruns =
                try recorder.viewWork.bodies(of: "HistoryPlays") - before
            #expect(
                reruns == 0,
                "the plays' body ran \(reruns) times for 30 steps"
            )
        }
    }

    private static func plays(by member: BridgeMemberRef) -> [BridgeHistoryPlay]
    {
        (0..<200)
            .map { index in
                BridgeHistoryPlay(
                    id: "play-\(index)",
                    track: BridgeListedTrack(
                        trackId: "track-\(index)",
                        display: BridgeTrackDisplay(
                            title: "Track \(index)",
                            artistLine: .named("Artist Name"),
                            albumId: "album-1",
                            releaseId: "release-1",
                            albumTitle: "Album Title",
                            coverImage: nil
                        ),
                        durationClock: BridgeDurationClock.length(ms: 180_000),
                        durationMs: 180_000,
                        rating: .hidden
                    ),
                    startedAt: 0,
                    playedOn: BridgeDay(year: 2026, month: 10, day: 18),
                    opensDay: index == 0,
                    member: member
                )
            }
    }
}
