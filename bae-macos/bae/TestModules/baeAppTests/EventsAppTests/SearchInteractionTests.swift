import AppKit
import BaeKit
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport

/// The person searches the library from the title bar's field and opens each
/// kind of result, in a window of the running app.
///
/// Spec, §2.1: the title bar's search field takes the keyboard when the person
/// chooses *Search* in the View menu or clicks the field; its results show in
/// a card under the field, and a result opens in the Library: an album or a
/// track opens in the album grid, and a person or a work opens its page in
/// place, with Back.
@MainActor
@Suite("Searching the library")
struct SearchInteractionTests {
    /// The oldest album, on the last row of the newest-first grid, and one of
    /// its 60 tracks, far down its detail.
    private static let farAlbum = "Album 00"
    private static let farTrack = "Album 00 Track 50"

    @Test("Search in the View menu gives the search field the keyboard")
    func viewMenuSearchFocusesTheField() async throws {
        try await GridWindow.open(.landscape) { run in
            #expect(!run.isEditingText)

            let over = try await run.overBudget(
                .focusSearchFromViewMenu,
                settling: "the search field to take the keys",
                until: { run.isEditingText }
            ) {
                try run.choose("Search", in: "View")
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on the search field gives it the keyboard")
    func clickFocusesTheField() async throws {
        try await GridWindow.open(.landscape) { run in
            #expect(!run.isEditingText)
            let field = try #require(try run.elements(of: .textField).first)

            let over = try await run.overBudget(
                .focusSearchByClick,
                settling: "the search field to take the keys",
                until: { run.isEditingText }
            ) {
                try run.click(centerOf: field)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Typing shows what the library holds in a card under the field")
    func typingShowsTheResults() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focusSearchField()
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .typeSearch,
                settling: "the results to show",
                until: {
                    uiStore.showSearchPopover
                        && uiStore.searchResults?.query == "Album 0"
                }
            ) {
                try run.type("Album 0")
            }

            #expect(try run.lists("Albums"))
            #expect(try run.lists("Tracks"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Typing what nothing matches shows No matches")
    func typingNothingToFindShowsNoMatches() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.focusSearchField()
            let uiStore = run.target.uiStore

            let over = try await run.overBudget(
                .typeSearchWithNoMatches,
                settling: "No matches to show",
                until: {
                    uiStore.showSearchPopover
                        && uiStore.searchResults?.query == "zzz"
                }
            ) {
                try run.type("zzz")
            }

            #expect(try run.lists("No matches"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A picked album far down the grid opens there")
    func pickedAlbumOpensInTheGrid() async throws {
        try await GridWindow.open(.landscape) { run in
            #expect(run.recording.card(Self.farAlbum) == nil)
            try await run.search(for: Self.farAlbum)
            let result = try await run.resultPoint(Self.farAlbum)

            let over = try await run.overBudget(
                .openSearchAlbum,
                settling: "the picked album to be in view, open",
                until: {
                    run.recording.card(Self.farAlbum) != nil
                        && (run.recording.passes().last?.detail?.height ?? 0)
                            > 40
                }
            ) {
                try run.click(at: result)
            }

            #expect(try run.lists("\(Self.farAlbum) Track 1"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A picked album opens in the Library from Import")
    func pickedAlbumOpensFromImport() async throws {
        try await GridWindow.open(.landscape) { run in
            // The newest album, on top of the grid, and one of the grid's top
            // row.
            let newest = "Album 39"
            let picked = "Album 38"
            try await run.showImport()
            try await run.search(for: picked)
            let result = try await run.resultPoint(picked)

            let over = try await run.overBudget(
                .openSearchAlbumFromImport,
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
                run.recording.card(newest) != nil,
                "the grid stays at its top"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A picked track far down the grid is scrolled into view")
    func pickedTrackIsScrolledIntoView() async throws {
        try await GridWindow.open(.landscape) { run in
            #expect(try !run.gridShows(Self.farTrack))
            try await run.search(for: Self.farTrack)
            let result = try await run.resultPoint(Self.farTrack)
            let mark = run.recording.mark()

            // The grid scrolls the album into view, opens its detail, reads
            // its tracks and scrolls the row into view, then says so.
            let over = try await run.overBudget(
                .openSearchTrack,
                settling: "the track's row to be revealed",
                until: { run.recording.has(.trackRevealed, since: mark) }
            ) {
                try run.click(at: result)
            }

            #expect(try run.gridShows(Self.farTrack))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A picked composer opens their page, with Back")
    func pickedComposerOpensTheirPage() async throws {
        try await openPage(
            searching: "Composer 01",
            result: "Composer 01",
            as: .openSearchComposer
        )
    }

    @Test("A picked work opens its page, with Back")
    func pickedWorkOpensItsPage() async throws {
        try await openPage(
            searching: "Work 01",
            result: "Work 01",
            as: .openSearchWork
        )
    }

    /// Searches `query` and picks the result titled `title`, and expects its
    /// page in place of the grid, with Back.
    private func openPage(
        searching query: String,
        result title: String,
        as interaction: Interaction
    ) async throws {
        try await GridWindow.open(.landscape) { run in
            let uiStore = run.target.uiStore
            try await run.search(for: query)
            let result = try await run.resultPoint(title)

            let over = try await run.overBudget(
                interaction,
                settling: "the page of \(title) to open",
                until: { !uiStore.libraryPages.isEmpty }
            ) {
                try run.click(at: result)
            }

            #expect(try run.lists(title))
            #expect(
                run.buttonNames().contains { $0.hasPrefix("Back to") },
                "the window has no Back: \(run.buttonNames())"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
