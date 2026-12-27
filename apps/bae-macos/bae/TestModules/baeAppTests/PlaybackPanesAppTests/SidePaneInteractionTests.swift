import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Side pane interactions", .serialized)
struct SidePaneInteractionTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("Queue opens the side pane and keeps the top album in view")
    func openQueueShowsQueueAndKeepsTheTopAlbum() async throws {
        try await Fixture.openWithGrid(scrollsGrid: true) { run, line in
            try await run.scroll(to: .middle)
            let point = try run.middle(of: "Queue")
            run.window.layoutIfNeeded()
            let before = run.recording.cardRows().prefix(2)
                .map { $0.map(\.title) }
            let top = try #require(before.first)
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.openQueuePane),
                on: line,
                perform: {
                    try run.click(at: point)
                },
                shows: { () throws in
                    #expect(try run.lists("Queue is empty"))
                    let after = try #require(run.recording.cardRows().first)
                        .map(\.title)
                    #expect(after.count < top.count)
                    #expect(!Set(after).isDisjoint(with: before.flatMap { $0 }))
                }
            )
        }
    }

    @Test("Queue closes the side pane and widens the grid")
    func closeQueueWithQueueButtonWidensGrid() async throws {
        try await Fixture.openWithGrid(pane: .queue, scrollsGrid: true) {
            run,
            line in
            try await run.scroll(to: .middle)
            let point = try run.middle(of: "Queue")
            let before = try #require(run.recording.cardRows().first)
                .map(\.title)
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.closeQueuePane),
                on: line,
                perform: {
                    try run.click(at: point)
                },
                shows: { () throws in
                    #expect(try !run.lists("Queue is empty"))
                    let after = try #require(run.recording.cardRows().first)
                        .map(\.title)
                    #expect(after.count > before.count)
                    #expect(!Set(after).isDisjoint(with: before))
                }
            )
        }
    }

    @Test("Close in the side pane returns its space to the library")
    func closeInPaneHidesThePane() async throws {
        try await Fixture.openWithGrid(pane: .queue) { run, line in
            let close = try run.middle(of: "Close")
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.closeSidePane),
                on: line,
                perform: {
                    try run.click(at: close)
                },
                shows: { () throws in
                    #expect(try run.element(named: "History", as: .tab) == nil)
                    #expect(try !run.lists("Queue is empty"))
                }
            )
        }
    }

    @Test("History in the side pane shows the plays the core lists")
    func historyTabShowsPlays() async throws {
        try await selectTab(
            "History",
            from: .queue,
            as: .history(.selectHistoryTab)
        ) {
            (run: HarnessWindow) throws in
            #expect(try run.lists(FakeHistory.runTitles[0]))
        }
    }

    @Test("Playlists in the side pane shows the empty playlist list")
    func playlistsTabShowsPlaylists() async throws {
        try await selectTab(
            "Playlists",
            from: .queue,
            as: .queueAndPlaylists(.selectPlaylistsTab)
        ) { (run: HarnessWindow) throws in
            #expect(try run.lists("No playlists"))
        }
    }

    @Test("Queue in the side pane returns to the queue rows")
    func queueTabShowsQueue() async throws {
        try await selectTab(
            "Queue",
            from: .history,
            as: .queueAndPlaylists(.selectQueueTab)
        ) {
            (run: HarnessWindow) throws in
            #expect(try run.lists("Queue is empty"))
        }
    }

    private func selectTab(
        _ name: String,
        from tab: SidePaneTab,
        as interaction: Interaction,
        shows: (HarnessWindow) throws -> Void
    ) async throws {
        let opensHistory = interaction == .history(.selectHistoryTab)
        try await Fixture.open(
            pane: tab,
            history: opensHistory
                ? FakeHistory.runLibrary()
                : FakeHistory(plays: [], people: [])
        ) { _, run, line in
            let point = try run.middle(of: name, as: .tab)
            try await run.checkPlaybackInteraction(
                interaction,
                on: line,
                call: opensHistory
                    ? RecordedCall("listView.history", "everyone") : nil,
                perform: {
                    try run.click(at: point)
                },
                shows: { () throws in
                    #expect(
                        try run.element(named: name, as: .tab)?.selected == true
                    )
                    try shows(run)
                }
            )
        }
    }

    @Test("Play in the queue card resumes the track and offers Pause")
    func playInQueueCardShowsPause() async throws {
        try await cardPlayback(
            playing: false,
            interaction: .queueAndPlaylists(.resumeFromQueueCard)
        )
    }

    @Test("Pause in the queue card pauses the track and offers Play")
    func pauseInQueueCardShowsPlay() async throws {
        try await cardPlayback(
            playing: true,
            interaction: .queueAndPlaylists(.pauseFromQueueCard)
        )
    }

    private func cardPlayback(playing: Bool, interaction: Interaction)
        async throws
    {
        try await Fixture.open(playing: playing, pane: .queue) {
            playback,
            run,
            line in
            let point = try cardButton(playing ? "Pause" : "Play", in: run)
            try await run.checkPlaybackInteraction(
                interaction,
                on: line,
                call: RecordedCall(playing ? "pause" : "resume")
            ) {
                playback.oweNowPlaying(
                    Fixture.current,
                    playing: !playing,
                    volume: 0.25,
                    muted: false
                )
            } perform: {
                try run.click(at: point)
            } shows: { () throws in
                _ = try cardButton(playing ? "Play" : "Pause", in: run)
                #expect(run.target.uiStore.selectedAlbumId == nil)
            }
        }
    }

    private func cardButton(_ label: String, in run: HarnessWindow) throws
        -> CGPoint
    {
        let button = try #require(
            run.elements(of: .button)
                .filter { run.names($0).contains(label) }
                .min(by: { $0.y < $1.y }),
            "the queue card offers \(label)"
        )
        let point = run.frame(of: button).center
        #expect(
            point.y < run.window.frame.height / 2,
            "\(label) is in the queue card"
        )
        return point
    }

    enum CardRegion: CaseIterable {
        case artwork, title, progress, padding

        func point(in card: CGRect) -> CGPoint {
            switch self {
            case .artwork:
                CGPoint(x: card.minX + 32, y: card.midY)
            case .title:
                CGPoint(x: card.minX + 132, y: card.minY + 26)
            case .progress:
                CGPoint(x: card.minX + 162, y: card.maxY - 18)
            case .padding:
                CGPoint(x: card.minX + 5, y: card.minY + 10)
            }
        }
    }

    @Test(
        "Clicking the queue card asks for the playing track and leaves the pane open",
        arguments: CardRegion.allCases
    )
    func queueCardRevealsThePlayingTrack(region: CardRegion) async throws {
        try await Fixture.open(pane: .queue) { _, run, line in
            let card = try run.control("Go to now playing")
            let point = region.point(in: run.frame(of: card))
            #expect(run.target.uiStore.selectedAlbumId == nil)
            let reveals = RecordedReveals(of: run.target.uiStore)
            try await run.checkPlaybackInteraction(
                .queueAndPlaylists(.goToNowPlayingFromQueue),
                on: line,
                perform: {
                    try run.click(at: point)
                },
                shows: {
                    try await Fixture.expectRevealed(by: reveals, in: run)
                    #expect(try run.element(named: "History", as: .tab) != nil)
                }
            )
        }
    }
}

extension SidePaneInteractionTests {
    /// No step presses Tab: AppKit puts a button in Tab's order while macOS's
    /// Keyboard navigation setting is on, which a test can turn on only in a
    /// hosted window.
    @Test("VoiceOver reads the pane's tabs and its close button, in order")
    func thePaneNamesItsControlsInOrder() async throws {
        try await Fixture.open(pane: .queue) { _, run, _ in
            let card = run.frame(of: try run.control("Go to now playing"))
            // The pane's controls above its card.
            let names = try run.nodes()
                .filter {
                    let point = run.frame(of: $0).center
                    return
                        ($0.role == HarnessWindow.Role.tab.rawValue
                        || $0.role == HarnessWindow.Role.button.rawValue)
                        && point.x > card.minX && point.y < card.minY
                }
                .flatMap(run.names)
            #expect(names == ["Queue", "Playlists", "History", "Close"])
        }
    }

    @Test("With the Queue tab open, a new play runs no body of the pane")
    func aChangeOfHistoryRendersNothingUnderTheQueue() async throws {
        let history = FakeHistory.runLibrary()
        var newest = history.plays[0]
        newest.id = "play-newest"
        try await Fixture.open(pane: .history, history: history) { _, run, _ in
            try run.press("Queue", as: .tab)
            try await run.settled()
            run.viewWork.startInteraction()
            run.handle.publishHistory([newest] + history.plays)
            try await run.settled()
            #expect(run.viewWork.bodyRuns == [:])
            #expect(try run.lists("Queue is empty"))
        }
    }

    @Test("A change of tab during a read shows no row of the earlier tab")
    func aChangeOfTabDuringAReadShowsNoRowOfTheEarlierTab() async throws {
        try await Fixture.open(
            pane: .queue,
            history: FakeHistory.runLibrary()
        ) { _, run, line in
            line.hold(read: "ListCountSubscription")
            line.hold(read: "ListViewSubscription")
            try run.press("History", as: .tab)
            try await run.settled()
            #expect(try !run.lists(FakeHistory.runTitles[0]))
            try run.press("Queue", as: .tab)
            try await run.settled()
            // Leaving History cancels its reads, so either may have no
            // answer left to hand on.
            line.handOn(read: "ListCountSubscription")
            try await run.settled()
            line.handOn(read: "ListViewSubscription")
            try await run.settled()
            #expect(try run.lists("Queue is empty"))
            #expect(try !run.lists(FakeHistory.runTitles[0]))
        }
    }
}
