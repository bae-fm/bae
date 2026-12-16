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
    private static let historyFixture = Result { try FakeHistory.runLibrary() }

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
            let uiStore = run.target.uiStore
            try await run.showHistory()
            let choice = try run.middle(
                of: HistoryWords.everyone,
                as: .popUpButton
            )
            let guest = FakeHistory.runGuest

            let over = try await run.overBudget(
                .showHistoryOfPerson,
                settling: "History to show \(guest.name)'s plays",
                until: { uiStore.historyPerson == guest.member }
            ) {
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

            try run.expectPageListing(title)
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

            try run.expectPageListing(title)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Play in a play's menu plays the track's release from the track")
    func playInTheMenuPlaysTheTrack() async throws {
        try await Self.menuCall(
            "Play",
            of: Self.titles[1],
            as: .playFromHistoryMenu,
            calls: "playRelease",
            with: "track-10-2"
        )
    }

    @Test("Play next in a play's menu puts the track first in Up next")
    func playNextInTheMenuPutsTheTrackFirst() async throws {
        try await Self.menuCall(
            "Play next",
            of: Self.titles[0],
            as: .playNextFromHistoryMenu,
            calls: "addPickedNext",
            with: "track-10-1"
        )
    }

    @Test("Add to queue in a play's menu puts the track last in Up next")
    func addToQueueInTheMenuPutsTheTrackLast() async throws {
        try await Self.menuCall(
            "Add to queue",
            of: Self.titles[0],
            as: .addToQueueFromHistoryMenu,
            calls: "addPickedToQueue",
            with: "track-10-1"
        )
    }

    /// Opens a window over the fake core and calls `body` with it, once the
    /// person's menu is there to open.
    private static func open(
        _ body: (FakeApp, GridWindow) async throws -> Void
    ) async throws {
        try await FakeApp.with(
            albums: FakeAlbumPage.runLibrary(),
            cover: FakeAlbumPage.runCover,
            history: try historyFixture.get()
        ) { app in
            app.handle.deliverSyncStatus(.fakeSynced())
            try await GridWindow.open(.landscape, on: app) { run in
                run.leavesHistoryClosed()
                try await run.settled("the person's menu to show") {
                    try run.element(named: "Your menu", as: .popUpButton)
                        != nil
                }
                try await body(app, run)
            }
        }
    }

    /// Chooses `line` in the menu of the play of `title` in History, and
    /// expects the fake core to be called `name` with the track `trackId`.
    private static func menuCall(
        _ line: String,
        of title: String,
        as interaction: Interaction,
        calls name: String,
        with trackId: String
    ) async throws {
        try await open { app, run in
            try await run.showHistory()
            let row = try run.playRow(title)

            let over = try await run.overBudget(
                interaction,
                settling: "the core to be called to \(line)",
                until: {
                    app.handle.line.calls.all.contains {
                        $0.name == name && $0.arguments.contains(trackId)
                    }
                }
            ) {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu(line)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The call that opens History's reads for the person `member`, or for
    /// everyone.
    private static func history(_ member: String?) -> RecordedCall {
        RecordedCall("listView.history", member ?? "everyone")
    }
}

extension GridWindow {
    /// Puts the side pane and its History choice back once the window has
    /// closed.
    fileprivate func leavesHistoryClosed() {
        let uiStore = target.uiStore
        afterwards {
            uiStore.selectSidePaneTab(.queue)
            uiStore.showHistory(of: nil)
        }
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
        for play in plays {
            let heading = HistoryWords.day(play.playedOn)
            #expect(try lists(heading), "History lists no heading \(heading)")
        }
    }

    /// Expects the album page, which the grid shows, to list `title`.
    fileprivate func expectPageListing(_ title: String) throws {
        let page = try pageFrame()
        #expect(
            try texts()
                .contains {
                    $0.text == title && page.contains($0.frame.center)
                },
            "the page lists no \(title)"
        )
    }
}
