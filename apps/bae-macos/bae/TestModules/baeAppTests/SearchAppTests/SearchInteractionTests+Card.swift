import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

// MARK: - The card and its tracks

/// Spec, §1.1: an outside click dismisses the results, and a press in a menu
/// or an alert over the window leaves them. §2.1: VoiceOver reads the card
/// after the window, and each track in it as one button.
extension SearchInteractionTests {
    /// The query whose answer has the first tracks of the far album.
    private static let tracksQuery = "Album 0"

    /// The first three tracks of the far album, as the search finds them.
    private static var foundTracks: [BridgeListedTrack] {
        let page = SearchFixture.album(SearchFixture.farAlbum)
        return page.page.trackList.trackGroups.flatMap(\.tracks).prefix(3)
            .map { page.listedTrack($0) }
    }

    private static let busy = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The library file is busy."
    )

    @Test("A failed search says why once and shows no card")
    func aFailedSearchSaysWhyOnceAndShowsNoCard() async throws {
        let query = "Album 0"
        try await SearchFixture.open { run, line, clock in
            run.handle.searchFailure.change { $0 = Self.busy }
            // The app's alert shows in the window that is the main one.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                try await run.focusSearchField()
                let over = try await run.overBudget(
                    .search(.typeFailingSearch),
                    settling: "the alert to show",
                    until: { run.questionPanel != nil },
                    { try await enter(query, in: run, clock: clock) }
                )

                let line = try #require(DisplayError(Self.busy)).line
                let alert = try #require(run.questionPanel)
                #expect(
                    try run.alertWords(in: alert)
                        .count { $0 == "Search failed: \(line)" } == 1
                )
                #expect(!run.target.uiStore.showSearchPopover)
                #expect(try !run.lists("No matches"))

                let overOK = try await run.overBudget(
                    .search(.closeSearchAlert),
                    settling: "the alert to close",
                    until: { run.questionPanel == nil },
                    { try run.queuedClick(try run.button("OK", of: alert)) }
                )

                #expect(run.target.uiStore.error(in: .main) == nil)
                #expect(searchCalls(run.handle.line) == callsForQuery(query))
                #expect(
                    over.isEmpty && overOK.isEmpty,
                    "\((over + overOK).joined(separator: "\n"))"
                )
            }
        }
    }

    @Test("A rated track is one button whose name ends with its rating")
    func aRatedTrackIsOneButtonThatSaysItsRating() async throws {
        let query = SearchFixture.farTrack
        var track = SearchFixture.farTrackRow
        track.rating = .stars(mine: .five)
        try await SearchFixture.open(
            results: [query: .fake(tracks: [track])]
        ) { run, line, clock in
            try await run.withKeyFocus {
                try await type(
                    query,
                    as: .search(.typeSearch),
                    in: run,
                    line: line,
                    clock: clock
                )

                let rating = "5 of 5 stars"
                let saying = try run.nodes()
                    .filter { node in
                        run.words(node).contains { $0.hasSuffix(rating) }
                    }
                #expect(
                    saying.map(\.role) == [HarnessWindow.Role.button.rawValue]
                )
                #expect(
                    saying.flatMap(run.names) == [
                        "Album 00 Track 50, Artist Name, Album 00, 3:00, 5 of 5 stars"
                    ]
                )
            }
        }
    }

    @Test("VoiceOver reads the card after the window, its heading first")
    func aScreenReaderReadsTheCardAfterTheWindow() async throws {
        let query = SearchFixture.farTrack
        try await SearchFixture.open(query: query) { run, line, clock in
            try await run.withKeyFocus {
                try await type(
                    query,
                    as: .search(.typeSearch),
                    in: run,
                    line: line,
                    clock: clock
                )

                let nodes = try run.nodes()
                let tab = try #require(
                    nodes.firstIndex {
                        $0.role == HarnessWindow.Role.tab.rawValue
                            && run.names($0).contains("Library")
                    }
                )
                let heading = try #require(
                    nodes.firstIndex { $0.textWords == "Tracks" }
                )
                let track = try #require(
                    nodes.firstIndex { run.isRow($0, titled: query) }
                )
                #expect(tab < heading && heading < track)
            }
        }
    }

    @Test("Escape hides the card, and a click in the field shows it again")
    func escapeHidesTheCardAndFocusShowsItAgain() async throws {
        let query = "Album 0"
        try await SearchFixture.open(results: SearchFixture.responses) {
            run,
            line,
            clock in
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )
                let field = try #require(
                    try run.elements(of: .textField).first
                )

                let overEscape = try await run.overBudget(
                    .search(.hideSearchByEscape),
                    settling: "the card to hide and the field to give up keys",
                    until: {
                        !run.target.uiStore.showSearchPopover
                            && !run.isEditingText
                    }
                ) {
                    try run.key(.escape)
                }

                #expect(try !listsFarAlbumResult(run))
                #expect(
                    try run.elements(of: .textField).first?.valueWords == query
                )

                let overClick = try await run.overBudget(
                    .search(.showSearchByClick),
                    settling: "the results of \(query) to show",
                    until: {
                        run.isEditingText && showsResults(for: query, in: run)
                    }
                ) {
                    try run.click(centerOf: field)
                }

                #expect(try listsFarAlbumResult(run))
                #expect(searchCalls(line) == callsForQuery(query))
                let over = overEscape + overClick
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Command-click and Shift-click pick tracks that the menu adds to the queue"
    )
    func commandAndShiftPickTracksThatTheMenuActsOn() async throws {
        let query = Self.tracksQuery
        let tracks = Self.foundTracks
        try await SearchFixture.open(
            results: [query: .fake(tracks: tracks)],
            // The badge's time stands still, so its going is no part of the
            // work.
            debounceClock: ManualClock()
        ) { run, line, clock in
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )

                let first = try middle(
                    ofResult: tracks[0].display.title,
                    in: run
                )
                let overPick = try await run.overBudget(
                    .search(.pickSearchTrack)
                ) {
                    try run.queuedClick(at: first, modifiers: .command)
                }
                let last = try middle(
                    ofResult: tracks[2].display.title,
                    in: run
                )
                let overExtend = try await run.overBudget(
                    .search(.extendSearchPicks)
                ) {
                    try run.queuedClick(at: last, modifiers: .shift)
                }
                let titles = tracks.map(\.display.title)
                #expect(try pickedResults(among: titles, in: run) == titles)
                #expect(showsResults(for: query, in: run))

                let overAdd = try await run.overBudget(
                    .search(.addSearchPicksToQueue)
                ) {
                    try run.rightClick(at: last)
                    try await run.chooseInMenu("Add to queue")
                }

                let list = BridgeTrackList.search(query: query)
                let ids = tracks.map(\.trackId)
                #expect(
                    line.calls.all.filter {
                        $0.name == "trackIdsBetween"
                            || $0.name == "addPickedToQueue"
                    } == [
                        .init(
                            "trackIdsBetween",
                            "\(list), \(ids[0]), \(ids[2])"
                        ),
                        .init("addPickedToQueue", "\(list), \(ids.sorted())"),
                    ]
                )
                #expect(showsResults(for: query, in: run))
                #expect(searchCalls(line) == callsForQuery(query))
                let over = overPick + overExtend + overAdd
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Results that arrive after a pick replace the ones shown")
    func anAnswerUpdatesTheCardWhileAResultIsPicked() async throws {
        let (query, typed) = ("Album 0", "0")
        try await SearchFixture.open(results: SearchFixture.responses) {
            run,
            line,
            clock in
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )
                try run.type(typed)
                try await clock.untilSleeps(begun: 2)
                try await run.settled("the search to wait for the pause")
            }

            let track = try middle(ofResult: SearchFixture.farTrack, in: run)
            try run.queuedClick(at: track, modifiers: .command)
            try await run.settled("the field to lose the keyboard") {
                !run.isEditingText
            }
            let over = try await run.overBudget(
                .search(.answerSearchAfterPick),
                settling: "the results of \(query + typed) to show",
                until: { showsResults(for: query + typed, in: run) }
            ) {
                clock.advance(by: .milliseconds(300))
            }

            try expectFarAlbumResults(run)
            #expect(
                searchCalls(line)
                    == callsForQuery(query)
                    + [.init("librarySearch.setQuery", query + typed)]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("OK in the alert of a failed Add to queue leaves the card open")
    func pressInAnAlertLeavesTheCard() async throws {
        let query = Self.tracksQuery
        let tracks = Self.foundTracks
        try await SearchFixture.open(
            results: [query: .fake(tracks: tracks)]
        ) { run, line, clock in
            run.handle.fakePlayback.pickedFailure.change { $0 = Self.busy }
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )
                let row = try middle(
                    ofResult: tracks[0].display.title,
                    in: run
                )
                try run.rightClick(at: row)
                try await run.chooseInMenu("Add to queue")
                try await run.settled("the alert to show") {
                    run.questionPanel != nil
                }
                let alert = try #require(run.questionPanel)
                let calls = line.calls.all
                #expect(
                    calls.last
                        == .init(
                            "addPickedToQueue",
                            "\(BridgeTrackList.release), \([tracks[0].trackId])"
                        )
                )

                let over = try await run.overBudget(
                    .search(.closeSearchAlert),
                    settling: "the alert to close",
                    until: { run.questionPanel == nil },
                    { try run.queuedClick(try run.button("OK", of: alert)) }
                )

                #expect(line.calls.all == calls)
                #expect(showsResults(for: query, in: run))
                #expect(try listsResult(tracks[0].display.title, in: run))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A click beside a track's menu closes the menu alone")
    func pressOutsideATracksMenuClosesTheMenuAlone() async throws {
        let query = Self.tracksQuery
        let tracks = Self.foundTracks
        try await SearchFixture.open(
            results: [query: .fake(tracks: tracks)]
        ) { run, line, clock in
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )
                let row = try middle(
                    ofResult: tracks[0].display.title,
                    in: run
                )
                try run.rightClick(at: row)
                try await run.settled("the track's menu to open") {
                    OpenMenu.line("Play next") != nil
                }
                let calls = line.calls.all

                let over = try await run.overBudget(
                    .search(.closeSearchTrackMenu),
                    settling: "the menu to close",
                    until: { OpenMenu.lines() == nil },
                    {
                        // The grid's left margin, which holds nothing to
                        // press.
                        try run.queuedClick(
                            at: CGPoint(x: 4, y: run.window.frame.height / 2),
                            modifiers: []
                        )
                    }
                )

                #expect(showsResults(for: query, in: run))
                #expect(try listsResult(tracks[0].display.title, in: run))
                #expect(line.calls.all == calls)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A resize that narrows the search field leaves the card's body alone")
    func aNarrowingFieldLeavesTheCardsBodyAlone() async throws {
        let query = SearchFixture.farAlbum
        try await SearchFixture.open(query: query) { run, line, clock in
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )
                // The field narrows only where the bar is short of room, as
                // it is from this width down to the window's narrowest.
                try await HostedResize.narrow(
                    run.window,
                    steps: 1,
                    stride: 400
                )
                let wider = try searchFieldWidth(in: run)
                let bodies = try run.recorder.viewWork
                    .bodies(of: "MacSearchCardContainer")

                try await HostedResize.narrow(
                    run.window,
                    steps: 10,
                    stride: 10
                )

                #expect(try searchFieldWidth(in: run) < wider)
                #expect(showsResults(for: query, in: run))
                #expect(
                    try run.recorder.viewWork
                        .bodies(of: "MacSearchCardContainer") == bodies
                )
            }
        }
    }

    private func searchFieldWidth(in run: GridWindow) throws -> CGFloat {
        run.frame(of: try #require(try run.elements(of: .textField).first))
            .width
    }

    @Test(
        "The card ends where the search field does",
        arguments: [LayoutDirection.leftToRight, .rightToLeft]
    )
    func theSearchCardOpensUnderItsField(direction: LayoutDirection)
        async throws
    {
        let title = SearchFixture.farAlbum
        try await SearchFixture.open(
            query: title,
            layoutDirection: direction
        ) { run, line, clock in
            try await run.withKeyFocus {
                try await type(
                    title,
                    as: .search(.typeSearch),
                    in: run,
                    line: line,
                    clock: clock
                )

                let buttons = try run.elements(of: .button)
                let row = run.frame(
                    of: try #require(result(title, in: buttons, on: run))
                )
                let menu = run.frame(
                    of: try #require(
                        try run.element(named: "Your menu", as: .popUpButton)
                    )
                )
                // A row is inset from the card's edge, and the field ends a
                // gap before the person's menu.
                if direction == .leftToRight {
                    #expect(
                        row.maxX + ThemeSpace.related
                            == menu.minX - ThemeSpace.group
                    )
                }
                else {
                    #expect(
                        row.minX - ThemeSpace.related
                            == menu.maxX + ThemeSpace.group
                    )
                }
            }
        }
    }

    /// The titles among `titles` whose result rows show as picked, in the rows'
    /// order.
    private func pickedResults(
        among titles: [String],
        in run: GridWindow
    ) throws -> [String] {
        try run.elements(of: .button)
            .filter { $0.selected == true }
            .compactMap { node in
                titles.first { run.isRow(node, titled: $0) }
            }
    }
}
