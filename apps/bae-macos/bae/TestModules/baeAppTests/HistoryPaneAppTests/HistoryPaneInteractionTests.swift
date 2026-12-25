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
        let calendar = Calendar.current
        let newest = Self.historyFixture.plays[0].playedOn
        let older = Self.historyFixture.plays[2].playedOn
        let noon = try #require(
            calendar.date(
                from: DateComponents(
                    year: Int(newest.year),
                    month: Int(newest.month),
                    day: Int(newest.day),
                    hour: 12
                )
            )
        )
        let pastMidnight = try #require(
            calendar.date(byAdding: .minute, value: 12 * 60 + 1, to: noon)
        )
        let moment = MovableMoment(noon)
        let center = NotificationCenter()
        let clock = DayClock(now: { moment.now }, center: center)
        try await Self.open(dayClock: clock) { _, run in
            try await run.showHistory()
            #expect(try run.shows("Today"))
            #expect(try run.shows("Yesterday"))

            let over = try await run.overBudget(
                .changeDayInHistory,
                settling: "History to word its days again",
                until: { try !run.shows("Today") }
            ) {
                moment.now = pastMidnight
                center.post(name: .NSCalendarDayChanged, object: nil)
            }

            #expect(try run.shows("Yesterday"))
            #expect(
                try run.shows(HistoryWords.day(older, now: pastMidnight))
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
        playAnswer: BridgePlaybackValues? = nil,
        dayClock: DayClock = .system,
        _ body: (FakeApp, HarnessWindow) async throws -> Void
    ) async throws {
        try await withApp(playAnswer: playAnswer) { app in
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
        playAnswer: BridgePlaybackValues? = nil,
        _ body: (FakeApp) async throws -> Void
    ) async throws {
        try await FakeApp.with(
            albums: albums,
            cover: FakeAlbumPage.runCover,
            history: historyFixture,
            playAnswer: playAnswer,
            body
        )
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

/// The moment a test's day clock reads, which the test moves.
@MainActor
private final class MovableMoment {
    var now: Date

    init(_ now: Date) {
        self.now = now
    }
}

extension HarnessWindow {
    /// Whether a text of the window reads `words`.
    fileprivate func shows(_ words: String) throws -> Bool {
        try texts().contains { $0.text == words }
    }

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
