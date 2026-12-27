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
/// the pane then shows, which album it asks the library to show or which calls
/// it makes, and the tests of the person's actions count each view's work
/// against a budget. The test of the person's menu opens the main window, whose
/// title bar has the menu; the others open the playback panes alone
/// (`PlaybackPanesScreen`).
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
    /// The names of the fake's reads of History's plays and of their count.
    private static let playsRead = "ListViewSubscription"
    private static let countRead = "ListCountSubscription"
    private static let locked = BridgeError.Diagnostic(
        category: .database,
        detail: "locked"
    )
    private static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "busy"
    )

    @Test("History in the person's menu lists the plays, newest first")
    func historyInThePersonsMenuListsThePlays() async throws {
        try await Self.openWindow { app, run in
            try await run.withKeyFocus {
                let uiStore = run.target.uiStore
                let avatar = try run.middle(of: "Your menu", as: .popUpButton)

                let over = try await run.overBudget(
                    .history(.openHistory),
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

            let over = try await run.overBudget(.history(.changeDayInHistory)) {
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
                let over = try await run.overBudget(
                    .history(.showHistoryOfPerson)
                ) {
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
                .history(.openAlbumFromHistoryByDoubleClick),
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
                    .history(.openAlbumFromHistoryMenu),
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
                    as: .history(.playFromHistoryMenu),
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
            as: .history(.playNextFromHistoryMenu),
            named: "addPickedNext",
            atFront: true
        )
    }

    @Test("Add to queue in a play's menu puts the track last in Up next")
    func addToQueueInTheMenuPutsTheTrackLast() async throws {
        try await Self.queueCall(
            "Add to queue",
            as: .history(.addToQueueFromHistoryMenu),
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

    @Test("Rows that arrive before their count move no row at the list's end")
    func rowsAheadOfTheirCountMoveNoRowAtTheEnd() async throws {
        let plays = (1...30).map(Self.numberedPlay)
        try await Self.open(history: Self.history(of: plays.dropFirst())) {
            app,
            run in
            try await run.showHistory(listing: plays[1].track.display.title)
            try await run.scrollHistoryToEnd()
            let before = try run.placedPlays()
            #expect(before.last?.title == plays.last?.track.display.title)

            app.line.hold(read: Self.countRead)
            try await run.counting(
                "rows arrive before their count",
                counter: run.viewWork
            ) {
                app.handle.publishHistory(plays)
                try await run.settled("History to take the new rows")
            }
            // The page draws nothing of the rows, so they run no body of it.
            #expect(run.viewWork.bodyRuns["MacHistoryPage"] == nil)
            #expect(app.line.handOn(read: Self.countRead))
            try await run.settled("History to take their count")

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

}

/// History's reads as they fail, arrive late and follow the view, and the menu
/// of picked plays.
extension HistoryPaneInteractionTests {
    @Test("A failed first read says why, and Retry reads again")
    func aFailedFirstReadOffersRetry() async throws {
        try await Self.open { app, run in
            app.handle.failHistory(plays: Self.busy, count: Self.busy)
            run.target.uiStore.openSidePane(.history)
            try await run.settled("History to say its read failed") {
                try run.lists("Could not read your library")
            }
            #expect(run.target.uiStore.alert.errors.isEmpty)
            app.handle.failHistory(plays: nil, count: nil)

            let over = try await run.overBudget(.history(.retryFailedHistory)) {
                try run.pressElement(named: { $0 == "Retry" })
            }

            #expect(try run.playTitles() == Self.titles)
            #expect(try !run.lists("Could not read your library"))
            #expect(
                app.handle.line.calls.all.filter { $0 == Self.history(nil) }
                    .count == 2
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A failed read is reported once, also after a later failure ends")
    func aFailureThatOutlastsALaterOneIsReportedOnce() async throws {
        try await Self.open { app, run in
            try await run.showHistory()
            let uiStore = run.target.uiStore
            let plays = Self.historyFixture.plays
            app.handle.failHistory(plays: Self.locked, count: Self.busy)
            app.handle.publishHistory(plays)
            try await run.settled("History's failures to be reported") {
                uiStore.alert.errors.count == 2
            }
            // The app made the count's read first, so it answers first.
            #expect(
                uiStore.alert.errors.map(\.error)
                    == [Self.busy, Self.locked].compactMap { DisplayError($0) }
            )
            // The alert says a failure once by itself, so the test dismisses
            // both to see whether the app reports one again.
            for error in uiStore.alert.errors {
                uiStore.dismissError(error.id)
            }

            app.line.hold(read: Self.playsRead)
            app.handle.failHistory(plays: nil, count: nil)
            app.handle.publishHistory(plays)
            try await run.settled()

            #expect(uiStore.alert.errors.isEmpty)
            #expect(try run.playTitles() == Self.titles)
        }
    }

    @Test("A quick second choice drops the first one's answer")
    func aQuickSecondChoiceDropsTheFirstOnesAnswer() async throws {
        let guest = FakeHistory.runGuest
        let other = FakeHistory.person("Other")
        var otherPlay = Self.numberedPlay(4)
        otherPlay.member = other
        let history = FakeHistory(
            plays: Self.historyFixture.plays + [otherPlay],
            people: Self.historyFixture.people + [other]
        )
        try await Self.open(history: history) { app, run in
            let titles = Self.titles + [otherPlay.track.display.title]
            try await run.showHistory(listing: titles[3])
            let choice = try run.middle(
                of: HistoryWords.everyone,
                as: .popUpButton
            )
            app.line.hold(read: Self.playsRead)
            app.line.hold(read: Self.countRead)

            var over: [String] = []
            try await run.withKeyFocus {
                for person in [guest, other] {
                    over += try await run.overBudget(
                        .history(.chooseHistoryPersonWhileReading)
                    ) {
                        try await run.choose(person.name, fromMenuAt: choice)
                    }
                    // The plays on screen stay until new ones arrive.
                    #expect(try run.playTitles() == titles)
                }
            }
            over += try await run.overBudget(.history(.showSecondChosenHistory))
            {
                // The first reads of each name are the second choice's: the
                // app ended the first choice's reads.
                #expect(app.line.handOn(read: Self.playsRead))
                #expect(app.line.handOn(read: Self.countRead))
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(try run.playTitles() == [titles[3]])
            #expect(
                try run.element(named: other.name, as: .popUpButton) != nil
            )
            #expect(
                app.line.calls.all.filter { $0.name == "listView.history" }
                    == [nil, guest.member, other.member].map(Self.history)
            )
        }
    }

    @Test("A menu command on picked plays names the shown history")
    func pickedPlaysActInTheHistoryOfTheShownPerson() async throws {
        let tracks = Self.historyFixture.plays.map(\.track.trackId)
        try await Self.open { app, run in
            try await run.showHistory()
            for title in [Self.titles[0], Self.titles[2]] {
                let row = try run.playRow(title)
                try run.queuedClick(at: row.center, modifiers: .command)
                try await run.settled("the row of \(title) to be picked")
            }
            let row = try run.playRow(Self.titles[2])
            let call = RecordedCall(
                "playPickedTracks",
                "\(BridgeTrackList.history(member: nil)), \([tracks[0], tracks[2]])"
            )

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .history(.playPickedFromHistoryMenu)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Play 2 tracks")
                }

                #expect(app.line.calls.all.contains(call))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("History keeps its top play where it is only below its top")
    func historyKeepsItsTopPlayOnlyBelowItsTop() async throws {
        let plays = (1...200).map(Self.numberedPlay)
        try await Self.open(history: Self.history(of: plays)) { app, run in
            try await run.showHistory(listing: plays[0].track.display.title)
            var keeps: Bool {
                app.line.calls.all
                    .last { $0.name == "history.setVisible" }?
                    .arguments.hasSuffix(", keeps") == true
            }
            #expect(!keeps)

            try await run.scrollHistory(to: 600)
            #expect(keeps)

            try await run.scrollHistory(to: 0)
            #expect(!keeps)
        }
    }

    /// The play on top is then too far up for the scroll view to build its row
    /// at the offset it had.
    @Test("Plays that leave above with the one the top edge cuts move no row")
    func playsThatLeaveWithTheCutOneMoveNoRowOnTheScreen() async throws {
        let plays = (1...200).map(Self.numberedPlay)
        try await Self.open(history: Self.history(of: plays)) { app, run in
            try await run.showHistory(listing: plays[0].track.display.title)
            try await run.scrollHistory(to: 5000)
            try await run.cutTopPlayAtItsTitle()
            let before = try run.placedPlays()
            let cut = try #require(before.first?.title)
            let index = try #require(
                plays.firstIndex { $0.track.display.title == cut }
            )
            let height = try run.historyRowsHeight()

            app.handle.publishHistory(
                Array(plays[..<5] + plays[(index + 1)...])
            )
            try await run.settled("the plays to leave") {
                try run.historyRowsHeight() < height
            }

            let after = try run.placedPlays().suffix(before.count - 1)
            let kept = before.dropFirst()
            #expect(after.map(\.title) == kept.map(\.title))
            // A scroll ends on a whole pixel, and the one before may not have.
            #expect(
                zip(after, kept).allSatisfy { abs($0.top - $1.top) <= 0.5 },
                "\(after), \(kept)"
            )
        }
    }

    @Test("History tells core which rows are near the view")
    func thePageReadsTheRowsNearTheView() async throws {
        let plays = (1...200).map(Self.numberedPlay)
        try await Self.open(history: Self.history(of: plays)) { _, run in
            try await run.showHistory(listing: plays[0].track.display.title)
            try run.expectRowsNearTheView(of: plays)

            try await run.scrollHistory(to: 3000)

            try run.expectRowsNearTheView(of: plays)
        }
    }
}

extension HistoryPaneInteractionTests {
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
        // The badge's time stands still, so its going is no part of the work.
        try await open(debounceClock: ManualClock()) { app, run in
            try await run.withKeyFocus {
                let playback = app.handle.fakePlayback
                playback.upNext.owe([existing])
                playback.queueStatus.owe(.fake(hasUpNext: true))
                try await run.historyMenuCall(
                    line,
                    of: track.display.title,
                    as: interaction,
                    calls: RecordedCall(name, "\(list), \([track.trackId])")
                ) {
                    playback.upNext.owe(entries)
                }
                run.target.uiStore.selectSidePaneTab(.queue)
                try await run.settled("Up next to show its tracks")
                #expect(try run.upNext() == entries.map(\.track.display.title))
            }
        }
    }

    /// Opens the playback panes alone over the fake core and calls `body`
    /// with them.
    private static func open(
        history: FakeHistory = historyFixture,
        playAnswer: BridgePlaybackValues? = nil,
        dayClock: DayClock = .system,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        _ body: (FakeApp, HarnessWindow) async throws -> Void
    ) async throws {
        try await withApp(history: history, playAnswer: playAnswer) { app in
            try await HarnessWindow.open(
                on: app,
                debounceClock: debounceClock
            ) {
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

    /// Expects the rows that History last told core are on screen to take in
    /// each play of `plays` on screen, but for one the top edge cuts, and to
    /// end within two screens of them.
    fileprivate func expectRowsNearTheView(of plays: [BridgeHistoryPlay])
        throws
    {
        let app = try #require(fake)
        let report = try #require(
            app.line.calls.all.last { $0.name == "history.setVisible" },
            "History told core no rows"
        )
        let rows = try #require(
            BridgeRowsOnScreen(recorded: report.arguments),
            "\(report.arguments)"
        )
        let ends = Int(rows.first)...Int(rows.last)
        let shown = try placedPlays()
            .map { placed in
                try #require(
                    plays.firstIndex { $0.track.display.title == placed.title }
                )
            }
        let first = try #require(shown.first)
        let last = try #require(shown.last)
        #expect(
            ends.lowerBound <= first + 1 && last <= ends.upperBound,
            "\(ends), \(shown)"
        )
        #expect(
            first - 2 * shown.count <= ends.lowerBound
                && ends.upperBound <= last + 2 * shown.count,
            "\(ends), \(shown)"
        )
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

    /// Scrolls History until the first title on screen is at the view's top,
    /// which cuts the row of that title's play.
    fileprivate func cutTopPlayAtItsTitle() async throws {
        let scroll = try historyScrollView()
        let content = try #require(window.contentView)
        let top =
            content.frame.height - scroll.convert(scroll.bounds, to: nil).maxY
        let play = try #require(placedPlays().first)
        try await scrollHistory(
            to: scroll.contentView.bounds.minY + (play.top - top).rounded(.down)
        )
    }

    /// Scrolls History's plays to their end, as the test's setup.
    fileprivate func scrollHistoryToEnd() async throws {
        let scroll = try historyScrollView()
        try await scrollHistory(
            to: historyRowsHeight() - scroll.contentView.bounds.height
        )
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
