import AppKit
import BaeKit
import BaeKitViews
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
/// side pane, in a window of the test's own over a fake core that gives the
/// run library's three plays (`FakeHistory.runLibrary`). Each test checks what
/// the pane then shows or which album it asks the library to show, which call
/// the action makes, and each view's work against its budget. The test of the
/// person's menu opens the main window, whose title bar has the menu; the
/// others open the playback panes alone (`PlaybackPanesScreen`).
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
    private static let historyFixture = FakeHistory.runLibrary()

    @Test("History in the person's menu lists the plays, newest first")
    func historyInThePersonsMenuListsThePlays() async throws {
        try await Self.openWindow { app, run in
            try await run.withKeyFocus {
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
                    try run.element(
                        named: HistoryWords.everyone,
                        as: .popUpButton
                    )
                        != nil
                )
                try run.expectDayHeadings(for: Self.historyFixture.plays)
                #expect(app.handle.line.calls.all.contains(Self.history(nil)))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The day headings change as the calendar day changes")
    func midnightChangesTodayOnce() async throws {
        let newest = Self.historyFixture.plays[0].playedOn
        let older = Self.historyFixture.plays[2].playedOn
        let dayClock = ManualDayClock(noonOf: newest)
        try await Self.open(dayClock: dayClock.clock) { _, run in
            try await run.showHistory()
            #expect(try run.lists("Today"))
            #expect(try run.lists("Yesterday"))

            let over = try await run.overBudget(.changeDayInHistory) {
                dayClock.passMidnight()
            }

            #expect(try !run.lists("Today"))
            #expect(try run.lists("Yesterday"))
            #expect(
                try run.lists(HistoryWords.day(older, now: dayClock.now))
            )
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

            try await run.withKeyFocus {
                let over = try await run.overBudget(.showHistoryOfPerson) {
                    try await run.choose(guest.name, fromMenuAt: choice)
                }

                #expect(
                    try run.element(named: guest.name, as: .popUpButton) != nil
                )
                #expect(try run.playTitles() == [Self.titles[2]])
                #expect(
                    app.handle.line.calls.all.contains(
                        Self.history(guest.member)
                    )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A double click on a play's row opens the track's album")
    func doubleClickOpensTheTracksAlbum() async throws {
        try await Self.open { _, run in
            try await run.showHistory()
            let title = Self.titles[0]
            let row = try run.playRow(title)
            let reveals = RecordedReveals(of: run.target.uiStore)

            let over = try await run.overBudget(
                .openAlbumFromHistoryByDoubleClick,
                settling: "the album of \(title) to open",
                until: { run.target.uiStore.selectedAlbumId == "album-10" }
            ) {
                try run.doubleClick(at: row.center)
            }

            try await reveals.expect(Self.firstPlayReveal)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Go to album in a play's menu opens the track's album")
    func goToAlbumInTheMenuOpensTheTracksAlbum() async throws {
        try await Self.open { _, run in
            try await run.showHistory()
            let title = Self.titles[0]
            let row = try run.playRow(title)
            let reveals = RecordedReveals(of: run.target.uiStore)

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .openAlbumFromHistoryMenu,
                    settling: "the album of \(title) to open",
                    until: { run.target.uiStore.selectedAlbumId == "album-10" }
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Go to album")
                }

                try await reveals.expect(Self.firstPlayReveal)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Play in a play's menu plays the track's release from the track")
    func playInTheMenuPlaysTheTrack() async throws {
        let track = Self.historyFixture.plays[1].track
        let playing = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: track.trackId,
                durationMs: track.durationMs
            ),
            display: .library(track: track)
        )
        let start = String(describing: Optional(track.trackId))
        try await Self.open(playAnswer: .fakePlaying(playing)) { _, run in
            try await run.withKeyFocus {
                try await run.historyMenuCall(
                    "Play",
                    of: track.display.title,
                    as: .playFromHistoryMenu,
                    calls: RecordedCall(
                        "playRelease",
                        "\(track.display.releaseId), \(start), false"
                    )
                )
                #expect(
                    try run.element(
                        startingWith: "Now playing, \(track.display.title) by ",
                        as: .button
                    ) != nil
                )
            }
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

    @Test(
        "A play that starts while the list is scrolled moves no row on screen"
    )
    func aPlayAboveMovesNoRowOnTheScreen() async throws {
        let plays = (1...30).map(Self.numberedPlay)
        try await Self.open(history: Self.history(of: plays.dropFirst())) {
            app,
            run in
            try await run.showHistory(listing: plays[1].track.display.title)
            try await run.scrollHistory(to: 600)
            let before = try run.placedPlays()
            #expect(!before.isEmpty)
            let height = try run.historyRowsHeight()

            app.handle.publishHistory(plays)
            try await run.settled("History to take the new play") {
                try run.historyRowsHeight() > height
            }

            #expect(try run.placedPlays() == before)
        }
    }

    @Test("A play above the first row of the list shows at the top")
    func aPlayAboveTheFirstRowOfTheListShowsAtTheTop() async throws {
        let plays = (1...30).map(Self.numberedPlay)
        try await Self.open(history: Self.history(of: plays.dropFirst())) {
            app,
            run in
            try await run.showHistory(listing: plays[1].track.display.title)
            let height = try run.historyRowsHeight()

            app.handle.publishHistory(plays)
            try await run.settled("History to take the new play") {
                try run.historyRowsHeight() > height
            }

            #expect(
                try run.placedPlays().first?.title
                    == plays[0].track.display.title
            )
        }
    }

    private static func queueCall(
        _ line: String,
        as interaction: Interaction,
        named name: String,
        atFront: Bool
    ) async throws {
        let plays = historyFixture.plays
        let track = plays[0].track
        let added = BridgeQueueEntry(entryId: "added", track: track)
        let existing = BridgeQueueEntry(
            entryId: "existing",
            track: plays[2].track
        )
        let entries = atFront ? [added, existing] : [existing, added]
        let list = BridgeTrackList.release
        try await open { app, run in
            try await run.withKeyFocus {
                let playback = app.handle.fakePlayback
                playback.upNext.owe([existing])
                playback.queueStatus.owe(.fake(upNextCount: 1))
                try await run.historyMenuCall(
                    line,
                    of: track.display.title,
                    as: interaction,
                    calls: RecordedCall(name, "\(list), \([track.trackId])")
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
    }
}

extension HistoryPaneInteractionTests {
    /// Opens the playback panes alone over the fake core and calls `body`
    /// with them.
    private static func open(
        history: FakeHistory = historyFixture,
        playAnswer: BridgePlaybackValues? = nil,
        dayClock: DayClock = .system,
        _ body: (FakeApp, HarnessWindow) async throws -> Void
    ) async throws {
        try await withApp(history: history, playAnswer: playAnswer) { app in
            try await HarnessWindow.open(on: app) {
                PlaybackPanesScreen().environment(\.dayClock, dayClock)
            } _: { run in
                try await body(app, run)
            }
        }
    }

    /// Opens the main window over the fake core and calls `body` with it,
    /// once the person's menu is there to open.
    private static func openWindow(
        _ body: (FakeApp, GridWindow) async throws -> Void
    ) async throws {
        try await withApp { app in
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

    private static func withApp(
        history: FakeHistory = historyFixture,
        playAnswer: BridgePlaybackValues? = nil,
        _ body: (FakeApp) async throws -> Void
    ) async throws {
        try await FakeApp.with(
            albums: albums,
            cover: FakeAlbumPage.runCover,
            history: history,
            playAnswer: playAnswer,
            body
        )
    }

    /// A play of one day, `number` places from the newest.
    private static func numberedPlay(_ number: Int) -> BridgeHistoryPlay {
        var play = historyFixture.plays[0]
        play.id = "play-\(number)"
        play.track.trackId = "track-\(number)"
        play.track.display.title = "Numbered Track \(number)"
        return play
    }

    private static func history(of plays: some Sequence<BridgeHistoryPlay>)
        -> FakeHistory
    {
        FakeHistory(plays: Array(plays), people: historyFixture.people)
    }

    /// The request to show the newest play's track in its album.
    private static var firstPlayReveal: AlbumReveal {
        let track = historyFixture.plays[0].track
        return AlbumReveal(
            albumId: track.display.albumId,
            trackId: track.trackId
        )
    }

    /// The call that opens History's reads for the person `member`, or for
    /// everyone.
    private static func history(_ member: String?) -> RecordedCall {
        RecordedCall("listView.history", member ?? "everyone")
    }
}

/// A play History lists, and where its title's top stands in the window.
private struct PlacedPlay: Equatable {
    let title: String
    let top: CGFloat
}

extension HarnessWindow {
    /// Checks a History command's call and hands on its effect before the
    /// test reads the screen.
    fileprivate func historyMenuCall(
        _ line: String,
        of title: String,
        as interaction: Interaction,
        calls call: RecordedCall,
        answer: () -> Void = {}
    ) async throws {
        let app = try #require(fake)
        try await showHistory()
        let row = try playRow(title)
        let over = try await overBudget(interaction) {
            try rightClick(at: row.center)
            try await chooseInMenu(line)
            try await Wait.until(
                "the fake to receive \(call), recorded \(app.line.calls.all)"
            ) {
                app.line.calls.all.contains(call)
            }
            answer()
        }
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// Opens the side pane on History, as the test's setup, and returns once
    /// the pane lists the plays.
    fileprivate func showHistory() async throws {
        target.uiStore.openSidePane(.history)
        try await settled("History to list the plays") {
            try playTitles() == FakeHistory.runTitles
        }
    }

    /// Opens the side pane on History, as the test's setup, and returns once
    /// the pane lists the play of `title`.
    fileprivate func showHistory(listing title: String) async throws {
        target.uiStore.openSidePane(.history)
        try await settled("History to list the play of \(title)") {
            try lists(title)
        }
    }

    /// The scroll view of History's plays.
    private func historyScrollView() throws -> NSScrollView {
        try #require(
            window.contentView?.firstDescendant(ofType: NSScrollView.self),
            "History has no scroll view"
        )
    }

    /// The height of all of History's rows.
    fileprivate func historyRowsHeight() throws -> CGFloat {
        try #require(historyScrollView().documentView).frame.height
    }

    /// Scrolls History's plays to `offset`, as the test's setup.
    fileprivate func scrollHistory(to offset: CGFloat) async throws {
        let scroll = try historyScrollView()
        scroll.contentView.scroll(to: NSPoint(x: 0, y: offset))
        scroll.reflectScrolledClipView(scroll.contentView)
        try await settled()
    }

    /// The plays whose titles are wholly on screen, top to bottom, each where
    /// it stands.
    fileprivate func placedPlays() throws -> [PlacedPlay] {
        let scroll = try historyScrollView()
        let content = try #require(window.contentView)
        var view = scroll.convert(scroll.bounds, to: nil)
        // The window's frames count from its bottom, the tree's from its top.
        view.origin.y = content.frame.height - view.maxY
        return try texts()
            .filter { $0.text.contains(" Track ") && view.contains($0.frame) }
            .sorted { $0.frame.midY < $1.frame.midY }
            .map { PlacedPlay(title: $0.text, top: $0.frame.minY) }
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
