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

/// The person searches the library from the title bar's field and opens each
/// kind of result, in a window over the fake core.
///
/// Spec, §2.1: the title bar's search field takes the keyboard when the person
/// chooses *Search* in the View menu or clicks the field; its results show in
/// a card under the field, and a result opens in the Library: an album or a
/// track opens in the album grid, and a person or a work opens its page in
/// place, with Back.
@MainActor
@Suite("Searching the library")
struct SearchInteractionTests {
    @Test("Search in the View menu gives the search field the keyboard")
    func viewMenuSearchFocusesTheField() async throws {
        try await SearchFixture.open { run, line, _ in
            try await run.withKeyFocus {
                #expect(!run.isEditingText)

                let over = try await run.overBudget(
                    .search(.focusSearchFromViewMenu),
                    settling: "the search field to take the keys",
                    until: { run.isEditingText }
                ) {
                    try run.choose("Search", in: "View")
                }

                #expect(searchCalls(line).isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A click on the search field gives it the keyboard")
    func clickFocusesTheField() async throws {
        try await SearchFixture.open { run, line, _ in
            try await run.withKeyFocus {
                #expect(!run.isEditingText)
                let field = try #require(try run.elements(of: .textField).first)

                let over = try await run.overBudget(
                    .search(.focusSearchByClick),
                    settling: "the search field to take the keys",
                    until: { run.isEditingText }
                ) {
                    try run.click(centerOf: field)
                }

                #expect(searchCalls(line).isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Typing shows albums and tracks in a card under the field")
    func typingShowsTheResults() async throws {
        let query = "Album 0"
        try await SearchFixture.open(query: query) { run, line, clock in
            try await run.withKeyFocus {
                try await type(
                    query,
                    as: .search(.typeSearch),
                    in: run,
                    line: line,
                    clock: clock
                )
                #expect(try run.lists("Albums"))
                #expect(try run.lists("Tracks"))
                let buttons = try run.elements(of: .button)
                #expect(
                    result(SearchFixture.farTrack, in: buttons, on: run) != nil
                )
                #expect(
                    result(SearchFixture.farAlbum, in: buttons, on: run) != nil
                )
                #expect(try !run.lists("No matches"))
            }
        }
    }

    @Test("Typing what nothing matches shows No matches")
    func typingNothingToFindShowsNoMatches() async throws {
        let query = "zzz"
        try await SearchFixture.open(query: query) { run, line, clock in
            try await run.withKeyFocus {
                try await type(
                    query,
                    as: .search(.typeSearchWithNoMatches),
                    in: run,
                    line: line,
                    clock: clock
                )
                #expect(try run.lists("No matches"))
                #expect(try !run.lists("Tracks"))
            }
        }
    }

    @Test("A picked album far down the grid opens there")
    func pickedAlbumOpensInTheGrid() async throws {
        let title = SearchFixture.farAlbum
        try await SearchFixture.open(query: title) { run, line, clock in
            #expect(run.recording.card(title) == nil)
            try await run.withKeyFocus {
                let result = try await search(
                    for: title,
                    in: run,
                    line: line,
                    clock: clock
                )

                // The grid rests once the detail's spring has: its last pass
                // runs no motion.
                let (change, over) = try await run.change(
                    counting: .search(.openSearchAlbum),
                    settling: "the picked album to be in view, open, at rest",
                    until: { restsOpen(title, in: run) }
                ) {
                    try run.click(at: result)
                }

                // The detail's opening takes the card the rest of the way to
                // the top in its one motion.
                let found = GridMotionChecks.laysOutOnce(
                    "open the picked album",
                    change.passes,
                    before: change.before,
                    ticks: run.recording.ticks()
                )
                #expect(found.isEmpty, "\(found.joined(separator: "\n"))")
                #expect(
                    run.recording.cardRows().first?
                        .contains { $0.title == title } == true,
                    "the album's card is in the top row"
                )
                #expect(try run.gridShows("\(title) Track 1"))
                expectSelectedAlbum(title, line: line)
                expectDismissedSearch(title, in: run, line: line)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A picked album opens in the Library from Import")
    func pickedAlbumOpensFromImport() async throws {
        let picked = SearchFixture.importResult
        try await SearchFixture.open(query: picked) { run, line, clock in
            try await run.showImport()
            try await run.withKeyFocus {
                let result = try await search(
                    for: picked,
                    in: run,
                    line: line,
                    clock: clock
                )

                let over = try await run.overBudget(
                    .search(.openSearchAlbumFromImport),
                    settling: "the picked album to be in view, open",
                    until: {
                        run.target.uiStore.activeSection == .library
                            && (run.recording.passes().last?.detail?.height ?? 0)
                                > 40
                    }
                ) {
                    try run.click(at: result)
                }

                #expect(try run.gridShows(picked))
                let library = try #require(
                    try run.element(named: "Library", as: .tab)
                )
                #expect(library.selected == true)
                #expect(
                    run.recording.card(SearchFixture.topAlbum) != nil,
                    "the grid stays at its top"
                )
                expectSelectedAlbum(picked, line: line)
                expectDismissedSearch(picked, in: run, line: line)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A picked track far down the grid is scrolled into view")
    func pickedTrackIsScrolledIntoView() async throws {
        let title = SearchFixture.farTrack
        try await SearchFixture.open(query: title) { run, line, clock in
            #expect(try !run.gridShows(title))
            try await run.withKeyFocus {
                let result = try await search(
                    for: title,
                    in: run,
                    line: line,
                    clock: clock
                )
                let mark = run.recording.mark()

                // The grid scrolls the album into view, opens its detail, reads
                // its tracks and scrolls the row into view, then says so.
                let over = try await run.overBudget(
                    .search(.openSearchTrack),
                    settling: "the track's row to be revealed",
                    until: { run.recording.has(.trackRevealed, since: mark) }
                ) {
                    try run.click(at: result)
                }

                #expect(try run.gridShows(title))
                expectDismissedSearch(title, in: run, line: line)
                let track = SearchFixture.farTrackRow
                let request = BridgeAlbumDetailRequest(
                    albumId: track.display.albumId,
                    chosenReleaseId: track.display.releaseId,
                    trackId: track.trackId
                )
                #expect(
                    line.calls.all.contains(
                        .init("albumTrackList.setId", "\(request)")
                    )
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A picked artist opens their page, with Back")
    func pickedArtistOpensTheirPage() async throws {
        let artist = SearchFixture.guest
        try await openPage(
            artist.name,
            as: .search(.openSearchArtist),
            calls: [.init("personHead.setId", artist.personId)]
        )
    }

    @Test("A picked composer opens their page, with Back")
    func pickedComposerOpensTheirPage() async throws {
        let composer = SearchFixture.people.composers[0]
        try await openPage(
            composer.name,
            as: .search(.openSearchComposer),
            calls: [.init("personHead.setId", composer.personId)]
        )
    }

    @Test("A picked work opens its page, with Back")
    func pickedWorkOpensItsPage() async throws {
        let work = SearchFixture.people.works[0].work
        try await openPage(
            work.title,
            as: .search(.openSearchWork),
            calls: [
                .init("workHead.setId", work.workId),
                .init("workParts.setId", work.workId),
                .init("workReleases.setId", work.workId),
                .init("workTracks.setId", work.workId),
                .init("workSections.setId", work.workId),
            ]
        )
    }
}

// MARK: - A hidden card

extension SearchInteractionTests {
    @Test(
        "A click in the card or on the field keeps the results, and one beside them hides them"
    )
    func onlyAClickOutsideHidesTheResults() async throws {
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
                let heading = run.frame(
                    of: try #require(
                        try run.nodes().first { $0.textWords == "Albums" }
                    )
                )
                let field = run.frame(
                    of: try #require(
                        try run.elements(of: .textField).first
                    )
                )
                let calls = line.calls.all

                // The heading is left of the field, where only the card's own
                // bounds keep a click.
                #expect(heading.midX < field.minX)
                let overInCard = try await clickKeepingResults(
                    of: query,
                    at: CGPoint(x: heading.midX, y: heading.midY),
                    as: .search(.clickInSearchResults),
                    in: run
                )
                // The magnifying glass before the field's text is above the
                // card.
                let overOnField = try await clickKeepingResults(
                    of: query,
                    at: CGPoint(x: field.minX - 8, y: field.midY),
                    as: .search(.clickSearchFieldWithResults),
                    in: run
                )

                let overBeside = try await run.overBudget(
                    .search(.clickBesideSearchResults),
                    settling: "the card to hide and the field to give up keys",
                    until: {
                        !run.target.uiStore.showSearchPopover
                            && !run.isEditingText
                    }
                ) {
                    try run.queuedClick(
                        at: CGPoint(x: heading.minX - 60, y: heading.midY),
                        modifiers: []
                    )
                }
                #expect(try !listsFarAlbumResult(run))

                #expect(line.calls.all == calls)
                let over = overInCard + overOnField + overBeside
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Typing on after a turn of the wheel hid the results shows them again"
    )
    func typingOnShowsTheHiddenResultsAgain() async throws {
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
                try turnWheelOutsideTheResults(run)
                try await run.settled("the card to hide") {
                    !run.target.uiStore.showSearchPopover
                }
                #expect(try !listsFarAlbumResult(run))
                #expect(run.isEditingText)

                let over = try await run.overBudget(
                    .search(.typeSearchAfterWheel),
                    settling: "the results of \(query + typed) to show",
                    until: { showsResults(for: query + typed, in: run) }
                ) {
                    try await enter(typed, in: run, clock: clock, sleeps: 2)
                }

                #expect(
                    searchCalls(line)
                        == callsForQuery(query)
                        + [.init("librarySearch.setQuery", query + typed)]
                )
                try expectFarAlbumResults(run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Typing a letter and deleting it shows the hidden results again"
    )
    func deletingATypedLetterShowsTheHiddenResultsAgain() async throws {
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
                try turnWheelOutsideTheResults(run)
                try await run.settled("the card to hide") {
                    !run.target.uiStore.showSearchPopover
                }
                #expect(try !listsFarAlbumResult(run))
                try run.type(typed)
                try await clock.untilSleeps(begun: 2)
                try await run.settled("the search to wait for the pause")

                let over = try await run.overBudget(
                    .search(.deleteTypedSearchAfterWheel),
                    settling: "the results of \(query) to show",
                    until: { showsResults(for: query, in: run) }
                ) {
                    try run.key(.delete)
                    try await endPause(in: run, clock: clock, sleeps: 3)
                }

                #expect(
                    searchCalls(line)
                        == callsForQuery(query)
                        + [.init("librarySearch.setQuery", query)]
                )
                #expect(try listsFarAlbumResult(run))
                #expect(try run.lists("Albums"))
                #expect(try run.lists("Tracks"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Replacing the text with a space hides the results")
    func replacingTheTextWithASpaceHidesTheResults() async throws {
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

                let over = try await run.overBudget(
                    .search(.replaceSearchWithSpace),
                    settling: "the results of \(query) to hide",
                    until: { !run.target.uiStore.showSearchPopover }
                ) {
                    try run.key(.a, modifiers: .command)
                    try run.type(" ")
                }

                #expect(try !listsFarAlbumResult(run))
                #expect(
                    searchCalls(line)
                        == callsForQuery(query)
                        + [.init("librarySearch.setQuery")]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Results that arrive after the field lost the keyboard stay hidden until it takes it back"
    )
    func lateResultsWaitForTheKeyboard() async throws {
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
                // The grid's left margin, which holds nothing to press.
                try run.queuedClick(
                    at: CGPoint(x: 4, y: run.window.frame.height / 2),
                    modifiers: []
                )
                try await run.settled("the field to lose the keyboard") {
                    !run.isEditingText
                }
                clock.advance(by: .milliseconds(300))
                try await run.settled("the results of \(query + typed)") {
                    run.searchResults?.query == query + typed
                }
                #expect(!run.target.uiStore.showSearchPopover)
                #expect(try !listsFarAlbumResult(run))

                let over = try await run.overBudget(
                    .search(.focusSearchWithResults),
                    settling: "the results of \(query + typed) to show",
                    until: {
                        run.isEditingText
                            && showsResults(for: query + typed, in: run)
                    }
                ) {
                    try run.key(.slash)
                }

                #expect(
                    searchCalls(line)
                        == callsForQuery(query)
                        + [.init("librarySearch.setQuery", query + typed)]
                )
                try expectFarAlbumResults(run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension SearchInteractionTests {
    @Test("A picked album opens in a right-to-left window")
    func pickedAlbumOpensFromRightToLeft() async throws {
        let title = SearchFixture.farAlbum
        try await SearchFixture.open(
            query: title,
            layoutDirection: .rightToLeft
        ) { run, line, clock in
            try await run.withKeyFocus {
                let result = try await search(
                    for: title,
                    in: run,
                    line: line,
                    clock: clock
                )

                // The field and its card are at the window's left.
                #expect(result.x < run.window.frame.width / 2)

                // The card's monitor of clicks outside it sees the press,
                // and the app answers the press before the release, as it
                // does while the person holds the button.
                let over = try await run.overBudget(
                    .search(.openSearchAlbum),
                    settling: "the picked album to be in view, open, at rest",
                    until: { restsOpen(title, in: run) }
                ) {
                    try run.take(.leftMouseDown, at: result)
                    try await run.settled("the app to answer the press")
                    try run.take(.leftMouseUp, at: result)
                }

                #expect(try run.gridShows("\(title) Track 1"))
                expectSelectedAlbum(title, line: line)
                expectDismissedSearch(title, in: run, line: line)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "From right to left, a click on the end of the field keeps the results"
    )
    func clickOnTheFieldsEndKeepsTheResultsFromRightToLeft() async throws {
        let query = "Album 0"
        try await SearchFixture.open(
            results: SearchFixture.responses,
            layoutDirection: .rightToLeft
        ) { run, line, clock in
            try await run.withKeyFocus {
                try await showResults(
                    for: query,
                    in: run,
                    line: line,
                    clock: clock
                )
                let field = run.frame(
                    of: try #require(
                        try run.elements(of: .textField).first
                    )
                )
                let calls = line.calls.all

                // The field reads from the right, so it ends at its left.
                let over = try await clickKeepingResults(
                    of: query,
                    at: CGPoint(x: field.minX + 8, y: field.midY),
                    as: .search(.clickSearchFieldWithResults),
                    in: run
                )

                #expect(line.calls.all == calls)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension SearchInteractionTests {
    func type(
        _ query: String,
        as interaction: Interaction,
        in run: GridWindow,
        line: OwedAnswers,
        clock: ManualClock
    ) async throws {
        try await run.focusSearchField()
        let over = try await run.overBudget(
            interaction,
            settling: "the results of \(query) to show",
            until: { showsResults(for: query, in: run) },
            { try await enter(query, in: run, clock: clock) }
        )
        #expect(searchCalls(line) == callsForQuery(query))
        #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
    }

    /// Types `text` and ends the pause the search waits for: the `sleeps`th
    /// the test's typing has begun.
    func enter(
        _ text: String,
        in run: GridWindow,
        clock: ManualClock,
        sleeps: Int = 1
    ) async throws {
        try run.type(text)
        try await endPause(in: run, clock: clock, sleeps: sleeps)
    }

    /// Ends the pause the search waits for after a key: the `sleeps`th the
    /// test's keys have begun.
    fileprivate func endPause(
        in run: GridWindow,
        clock: ManualClock,
        sleeps: Int
    ) async throws {
        try await clock.untilSleeps(begun: sleeps)
        try await run.settled("the search subscription to open")
        clock.advance(by: .milliseconds(300))
    }

    /// Turns the wheel outside the search results, through what their monitor
    /// calls for such a turn: AppKit has no documented way to make a wheel
    /// event for a window, and the monitor takes only its window's events.
    fileprivate func turnWheelOutsideTheResults(_ run: GridWindow) throws {
        let monitor = try #require(
            run.window.contentView?
                .firstDescendant(ofType: SearchDismissMonitor.MonitorView.self)
        )
        monitor.dismissal.onScrollAway()
    }

    /// Clicks at `point`, which keeps the results of `query` showing, and
    /// returns each view type over `interaction`'s budget.
    fileprivate func clickKeepingResults(
        of query: String,
        at point: CGPoint,
        as interaction: Interaction,
        in run: GridWindow
    ) async throws -> [String] {
        let over = try await run.overBudget(
            interaction,
            settling: "the card to keep the results",
            until: { showsResults(for: query, in: run) },
            { try run.queuedClick(at: point, modifiers: []) }
        )
        #expect(try listsFarAlbumResult(run))
        return over
    }

    func showsResults(for query: String, in run: GridWindow) -> Bool {
        run.target.uiStore.showSearchPopover
            && run.searchResults?.query == query
    }

    func result(
        _ title: String,
        in buttons: [AccessibilityTree.Node],
        on run: GridWindow
    ) -> AccessibilityTree.Node? {
        buttons.first { run.isRow($0, titled: title) }
    }

    /// Whether the window lists `SearchFixture.farAlbum`, which only the card
    /// shows here: the album's place in the grid is below the window.
    func listsFarAlbumResult(_ run: GridWindow) throws -> Bool {
        try listsResult(SearchFixture.farAlbum, in: run)
    }

    func listsResult(_ title: String, in run: GridWindow) throws -> Bool {
        try result(title, in: run.elements(of: .button), on: run) != nil
    }

    /// Checks that the card shows the answer for "Album 00", which has its
    /// album and, unlike the answer for "Album 0", no track.
    func expectFarAlbumResults(_ run: GridWindow) throws {
        #expect(try listsFarAlbumResult(run))
        #expect(try run.lists("Albums"))
        #expect(try !run.lists("Tracks"))
    }

    func showResults(
        for query: String,
        in run: GridWindow,
        line: OwedAnswers,
        clock: ManualClock
    ) async throws {
        try await run.focusSearchField()
        try await enter(query, in: run, clock: clock)
        try await run.settled("the results of \(query) to show") {
            showsResults(for: query, in: run)
        }
        #expect(searchCalls(line) == callsForQuery(query))
    }

    fileprivate func search(
        for title: String,
        in run: GridWindow,
        line: OwedAnswers,
        clock: ManualClock
    ) async throws -> CGPoint {
        try await showResults(for: title, in: run, line: line, clock: clock)
        return try middle(ofResult: title, in: run)
    }

    func middle(ofResult title: String, in run: GridWindow) throws -> CGPoint {
        let buttons = try run.elements(of: .button)
        let button = try #require(result(title, in: buttons, on: run))
        let frame = run.frame(of: button)
        return CGPoint(x: frame.midX, y: frame.midY)
    }

    fileprivate func openPage(
        _ title: String,
        as interaction: Interaction,
        calls expected: [RecordedCall]
    ) async throws {
        try await SearchFixture.open(query: title) { run, line, clock in
            try await run.withKeyFocus {
                let result = try await search(
                    for: title,
                    in: run,
                    line: line,
                    clock: clock
                )
                let uiStore = run.target.uiStore
                let over = try await run.overBudget(
                    interaction,
                    settling: "the page of \(title) to open",
                    until: { !uiStore.libraryPages.isEmpty }
                ) {
                    try run.click(at: result)
                }

                try run.expectPage(of: title)
                expectDismissedSearch(title, in: run, line: line)
                let names = Set(expected.map(\.name))
                #expect(
                    line.calls.all.filter { names.contains($0.name) }
                        == expected
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Whether the last pass of the grid draws `title`'s card with its album
    /// open and runs no motion.
    fileprivate func restsOpen(_ title: String, in run: GridWindow) -> Bool {
        guard let pass = run.recording.passes().last else { return false }
        return !pass.motion && (pass.detail?.height ?? 0) > 40
            && run.recording.card(title) != nil
    }

    fileprivate func expectSelectedAlbum(_ title: String, line: OwedAnswers) {
        let albumId = SearchFixture.album(title).album.id
        #expect(
            line.calls.all.filter { $0.name == "albumHead.setId" } == [
                .init("albumHead.setId", albumId)
            ]
        )
    }

    func callsForQuery(_ query: String) -> [RecordedCall] {
        [
            .init("search"),
            .init("subscribeLibrarySearch"),
            .init("librarySearch.setQuery", query),
        ]
    }

    fileprivate func expectDismissedSearch(
        _ query: String,
        in run: GridWindow,
        line: OwedAnswers
    ) {
        #expect(!run.target.uiStore.showSearchPopover)
        #expect(!run.isEditingText)
        #expect(
            searchCalls(line)
                == callsForQuery(query) + [.init("librarySearch.setQuery")]
        )
    }

    func searchCalls(_ line: OwedAnswers) -> [RecordedCall] {
        line.calls.all.filter {
            $0.name == "search" || $0.name == "subscribeLibrarySearch"
                || $0.name == "librarySearch.setQuery"
        }
    }
}
