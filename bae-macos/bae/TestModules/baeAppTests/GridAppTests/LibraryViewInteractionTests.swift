import BaeKit
import CoreGraphics
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

/// The person switches the Library's view with the view name's menu, sorts
/// the views and scrolls the album grid, in a window of the running app.
///
/// Spec, §2.1: "The library shows one view at a time: albums, artists or
/// composers. The view's name identifies its page, and its menu switches
/// views." The albums are sorted by title, artist, year or date added, either
/// way. *How the album grid moves*: the library's heading above the grid
/// collapses as the grid scrolls through its first 64 points.
@MainActor
@Suite("Switching, sorting and scrolling the Library's views")
struct LibraryViewInteractionTests {
    @Test("Artists in the view's menu shows the artists")
    func artistsShowsTheArtists() async throws {
        try await showView(
            "Artists",
            of: .albums,
            as: .showArtists,
            mode: .artists,
            listing: "Artist"
        )
    }

    @Test("Composers in the view's menu shows the composers")
    func composersShowsTheComposers() async throws {
        try await showView(
            "Composers",
            of: .artists,
            as: .showComposers,
            mode: .composers,
            listing: "Composer 01"
        )
    }

    @Test("Albums in the view's menu shows the album grid")
    func albumsShowsTheAlbumGrid() async throws {
        try await GridWindow.open(.landscape) { run in
            let uiStore = run.target.uiStore
            uiStore.setLibraryBrowserMode(.artists)
            try await run.settled("the artists to show") {
                try run.element(named: "Artist", as: .button) != nil
            }
            let heading = try run.middle(of: "Artists", as: .popUpButton)

            let over = try await run.overBudget(
                .showAlbums,
                settling: "the album grid to show",
                until: {
                    uiStore.libraryBrowserMode == .albums
                        && run.recording.cardRows().count >= 2
                }
            ) {
                try await run.choose("Albums", fromMenuAt: heading)
            }

            #expect(run.recording.card("Album 39") != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The sort's direction button puts the oldest album first")
    func directionReversesTheAlbums() async throws {
        try await GridWindow.open(.landscape) { run in
            restoreSort(run.session.albums, in: run)
            let direction = try run.middle(of: "Descending")

            let over = try await run.overBudget(
                .reverseAlbumSort,
                settling: "the oldest album to be first",
                until: {
                    run.recording.cardRows().first?.first?.title == "Album 00"
                }
            ) {
                try run.click(at: direction)
            }

            #expect(try run.element(named: "Ascending", as: .button) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Add sort criterion adds a pill for the field chosen")
    func addingACriterionAddsItsPill() async throws {
        try await GridWindow.open(.landscape) { run in
            let albums = run.session.albums
            restoreSort(albums, in: run)
            let add = try run.middle(
                of: "Add sort criterion",
                as: .popUpButton
            )

            let over = try await run.overBudget(
                .addAlbumSortCriterion,
                settling: "the title to be a second criterion",
                until: {
                    albums.sortCriteria.map(\.field) == [.dateAdded, .title]
                }
            ) {
                try await run.choose("Title", fromMenuAt: add)
            }

            #expect(try run.element(named: "Title", as: .popUpButton) != nil)
            // No two albums were added at one time, so the order stays.
            #expect(
                run.recording.cardRows().first?.first?.title == "Album 39"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The composers' direction button reverses the composers")
    func directionReversesTheComposers() async throws {
        try await GridWindow.open(.landscape) { run in
            let uiStore = run.target.uiStore
            restoreSort(run.session.composers, in: run)
            uiStore.setLibraryBrowserMode(.composers)
            try await run.settled("the composers to show") {
                try run.element(named: "Composer 02", as: .button) != nil
            }
            #expect(try Self.first(of: "Composer 01", "Composer 02", in: run))
            let direction = try run.middle(of: "Ascending")

            let over = try await run.overBudget(
                .reverseComposerSort,
                settling: "the composers to reverse",
                until: {
                    run.session.composers.sortCriteria.first?.direction
                        == .descending
                }
            ) {
                try run.click(at: direction)
            }

            #expect(try Self.first(of: "Composer 02", "Composer 01", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A scroll of the album grid collapses the heading")
    func scrollCollapsesTheHeading() async throws {
        try await GridWindow.open(.landscape) { run in
            let before = try #require(run.recording.passes().last)
            let heading = try #require(before.heading)

            let over = try await run.overBudget(
                .scrollAlbumGrid,
                settling: "the grid to have scrolled",
                until: {
                    (run.recording.passes().last?.offset ?? 0) > before.offset
                }
            ) {
                try await run.scroll(by: 300)
            }

            let after = try #require(run.recording.passes().last?.heading)
            #expect(after.minY < heading.minY - 5)
            #expect(run.recording.card("Album 39") == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Chooses `line` in the menu of the name of the view `shown`, and
    /// expects the view `mode` to list `name`.
    private func showView(
        _ line: String,
        of shown: LibraryBrowserMode,
        as interaction: Interaction,
        mode: LibraryBrowserMode,
        listing name: String
    ) async throws {
        try await GridWindow.open(.landscape) { run in
            let uiStore = run.target.uiStore
            uiStore.setLibraryBrowserMode(shown)
            try await run.settled("\(shown.displayName) to show") {
                try run.element(
                    named: shown.displayName,
                    as: .popUpButton
                ) != nil
            }
            let heading = try run.middle(
                of: shown.displayName,
                as: .popUpButton
            )

            let over = try await run.overBudget(
                interaction,
                settling: "\(line) to show",
                until: { uiStore.libraryBrowserMode == mode }
            ) {
                try await run.choose(line, fromMenuAt: heading)
            }

            #expect(try run.element(named: name, as: .button) != nil)
            #expect(try run.element(named: line, as: .popUpButton) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Whether the row of `first` stands above the row of `second`.
    private static func first(
        of first: String,
        _ second: String,
        in run: GridWindow
    ) throws -> Bool {
        try run.middle(of: first).y < run.middle(of: second).y
    }
}

/// Puts the sort of `slot` back once the window has closed.
@MainActor
private func restoreSort<
    List: WarmList,
    Criterion: SortCriterionRepresentable & Codable
>(_ slot: BrowseListSlot<List, Criterion>, in run: GridWindow) {
    let criteria = slot.sortCriteria
    run.afterwards { slot.setSortCriteria(criteria) }
}
