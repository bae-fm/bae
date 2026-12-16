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
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person opens History from their menu and works with its plays in the
/// side pane of a window of the test's own, over a fake core that gives the
/// run library's three plays (`FakeHistory.runLibrary`). Each test checks what
/// the pane or the album page then shows and which call the action makes, and
/// each view's work against its budget.
///
/// Spec, §5.3, *History*: the person's menu opens History as a tab of the side
/// pane, which lists the plays newest first under the day they were played,
/// shows the selected filter, and offers the people it can show; §9.7: a
/// double click on a play's row opens the track's album at the track, and the
/// row's menu offers Play, Play next, Add to queue and Go to album.
@MainActor
@Suite("History in the side pane", .serialized)
struct HistoryPaneInteractionTests {
    private static let titles = FakeHistory.runTitles
    private static let albums = FakeAlbumPage.runLibrary()
    private static let historyFixture = Result {
        try FakeHistory.runLibrary(albums: albums)
    }

    @Test("History in the person's menu lists the plays, newest first")
    func historyInThePersonsMenuListsThePlays() async throws {
        try await Self.open { app, run in
            let uiStore = run.target.uiStore
            let avatar = try run.middle(of: "Your menu", as: .popUpButton)

            let over = try await run.overBudget(
                .openHistory,
                settling: "History to list the plays",
                until: {
                    uiStore.showSidePane && uiStore.sidePaneTab == .history
                }
            ) {
                try await run.choose("History", fromMenuAt: avatar)
            }

            #expect(try run.playTitles() == Self.titles)
            #expect(
                try run.element(named: HistoryWords.everyone, as: .popUpButton)
                    != nil
            )
            try run.expectDayHeadings(for: Self.historyFixture.get().plays)
            #expect(app.handle.line.calls.all.contains(Self.history(nil)))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A person's name in the choice shows that person's plays")
    func aPersonsNameInTheChoiceShowsTheirPlays() async throws {
        try await Self.open { app, run in
            try await run.showHistory()
            let choice = try run.middle(
                of: HistoryWords.everyone,
                as: .popUpButton
            )
            let guest = FakeHistory.runGuest

            let over = try await run.overBudget(.showHistoryOfPerson) {
                try await run.choose(guest.name, fromMenuAt: choice)
            }

            #expect(
                try run.element(named: guest.name, as: .popUpButton) != nil
            )
            #expect(try run.playTitles() == [Self.titles[2]])
            #expect(
                app.handle.line.calls.all.contains(Self.history(guest.member))
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A double click on a play's row opens the track's album")
    func doubleClickOpensTheTracksAlbum() async throws {
        try await Self.open { _, run in
            try await run.showHistory()
            let title = Self.titles[0]
            let row = try run.playRow(title)

            let over = try await run.overBudget(
                .openAlbumFromHistoryByDoubleClick,
                settling: "the album of \(title) to open",
                until: { run.target.uiStore.selectedAlbumId == "album-10" }
            ) {
                try run.doubleClick(at: row.center)
            }

            #expect(
                try run.pageWords().contains(title),
                "the page lists no \(title)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Go to album in a play's menu opens the track's album")
    func goToAlbumInTheMenuOpensTheTracksAlbum() async throws {
        try await Self.open { _, run in
            try await run.showHistory()
            let title = Self.titles[0]
            let row = try run.playRow(title)

            let over = try await run.overBudget(
                .openAlbumFromHistoryMenu,
                settling: "the album of \(title) to open",
                until: { run.target.uiStore.selectedAlbumId == "album-10" }
            ) {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Go to album")
            }

            #expect(
                try run.pageWords().contains(title),
                "the page lists no \(title)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Play in a play's menu plays the track's release from the track")
    func playInTheMenuPlaysTheTrack() async throws {
        let track = try Self.historyFixture.get().plays[1].track
        let playing = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: track.trackId,
                durationMs: track.durationMs
            ),
            display: .library(track: track)
        )
        let start = String(describing: Optional(track.trackId))
        try await Self.open { app, run in
            try await Self.menuCall(
                "Play",
                of: track.display.title,
                as: .playFromHistoryMenu,
                calls: RecordedCall(
                    "playRelease",
                    "\(track.display.releaseId), \(start), false"
                ),
                in: run,
                app: app
            ) {
                app.handle.fakePlayback.playbackValues.owe(
                    .fakePlaying(playing)
                )
            }
            #expect(
                try run.element(
                    startingWith: "Now playing, \(track.display.title) by ",
                    as: .button
                ) != nil
            )
        }
    }

    @Test("Play next in a play's menu puts the track first in Up next")
    func playNextInTheMenuPutsTheTrackFirst() async throws {
        try await Self.queueCall(
            "Play next",
            as: .playNextFromHistoryMenu,
            named: "addPickedNext",
            atFront: true
        )
    }

    @Test("Add to queue in a play's menu puts the track last in Up next")
    func addToQueueInTheMenuPutsTheTrackLast() async throws {
        try await Self.queueCall(
            "Add to queue",
            as: .addToQueueFromHistoryMenu,
            named: "addPickedToQueue",
            atFront: false
        )
    }

    private static func queueCall(
        _ line: String,
        as interaction: Interaction,
        named name: String,
        atFront: Bool
    ) async throws {
        let plays = try historyFixture.get().plays
        let track = plays[0].track
        let added = BridgeQueueEntry(entryId: "added", track: track)
        let existing = BridgeQueueEntry(
            entryId: "existing",
            track: plays[2].track
        )
        let entries = atFront ? [added, existing] : [existing, added]
        let list = BridgeTrackList.release
        try await open { app, run in
            let playback = app.handle.fakePlayback
            playback.upNext.owe([existing])
            playback.queueStatus.owe(.fake(upNextCount: 1))
            try await menuCall(
                line,
                of: track.display.title,
                as: interaction,
                calls: RecordedCall(name, "\(list), \([track.trackId])"),
                in: run,
                app: app
            ) {
                playback.upNext.owe(entries)
                playback.queueStatus.owe(
                    .fake(upNextCount: UInt32(entries.count))
                )
            }
            run.target.uiStore.selectSidePaneTab(.queue)
            try await run.settled("Up next to show its tracks")
            #expect(try run.upNext() == entries.map(\.track.display.title))
        }
    }

    /// Opens a window over the fake core and calls `body` with it, once the
    /// person's menu is there to open.
    private static func open(
        _ body: (FakeApp, GridWindow) async throws -> Void
    ) async throws {
        try await FakeApp.with(
            albums: albums,
            cover: FakeAlbumPage.runCover,
            history: try historyFixture.get()
        ) { app in
            app.handle.deliverSyncStatus(.fakeSynced())
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.settled("the person's menu to show") {
                    try run.element(named: "Your menu", as: .popUpButton)
                        != nil
                }
                try await body(app, run)
            }
        }
    }

    /// Performs the menu command, checks its call and hands on its effect
    /// before the test reads the screen.
    private static func menuCall(
        _ line: String,
        of title: String,
        as interaction: Interaction,
        calls call: RecordedCall,
        in run: GridWindow,
        app: FakeApp,
        answer: () -> Void
    ) async throws {
        try await run.showHistory()
        let row = try run.playRow(title)
        let over = try await run.overBudget(
            interaction,
            settling: "the app to show the effect of \(line)",
            until: { true }
        ) {
            try run.rightClick(at: row.center)
            try await run.chooseInMenu(line)
            try await Wait.until(
                "the fake to receive \(call), recorded \(app.line.calls.all)"
            ) {
                app.line.calls.all.contains(call)
            }
            answer()
        }

        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// The call that opens History's reads for the person `member`, or for
    /// everyone.
    private static func history(_ member: String?) -> RecordedCall {
        RecordedCall("listView.history", member ?? "everyone")
    }
}

extension GridWindow {
    /// Opens the side pane on History, as the test's setup, and returns once
    /// the pane lists the plays.
    fileprivate func showHistory() async throws {
        target.uiStore.openSidePane(.history)
        try await settled("History to list the plays") {
            try playTitles() == FakeHistory.runTitles
        }
    }

    /// The titles of the plays History lists, top to bottom.
    fileprivate func playTitles() throws -> [String] {
        try texts().filter { $0.text.contains(" Track ") }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map(\.text)
    }

    /// Where the row of the play of `title` stands.
    fileprivate func playRow(_ title: String) throws -> CGRect {
        try #require(
            texts().first { $0.text == title }?.frame,
            "History lists no play of \(title)"
        )
    }

    /// Expects a heading for each day that a play was played on, worded as
    /// the app words it.
    fileprivate func expectDayHeadings(for plays: [BridgeHistoryPlay]) throws {
        let now = Date.now
        let headings = Set(
            plays.map { HistoryWords.day($0.playedOn, now: now) }
        )
        let words = Set(try texts().map(\.text))
        for heading in headings {
            #expect(
                words.contains(heading),
                "History lists no heading \(heading)"
            )
        }
    }
}
