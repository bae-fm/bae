import BaeKit
import CoreGraphics
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

/// The person sorts the albums and artists views of this bundle's library,
/// where several artists have albums, in a window of the running app.
///
/// Spec, §2.1: the grid sorts by title, artist, year or date added, either
/// way; the artist list is sorted by name or album count.
@MainActor
@Suite("Sorting the albums and artists")
struct LibrarySortInteractionTests {
    /// The albums credited to Singer (bae-macos/app-tests-library.py).
    private static let singers: Set = [
        "Album 01", "Album 02", "Album 03", "Album 04",
    ]

    @Test("Artist in a criterion's menu sorts the albums by artist")
    func fieldMenuSortsByArtist() async throws {
        try await GridWindow.open(.landscape) { run in
            let albums = run.session.albums
            Self.restoreAlbumSort(run)
            let field = try run.middle(of: "Date added", as: .popUpButton)

            let over = try await run.overBudget(
                .changeAlbumSortField,
                settling: "the albums to sort by artist",
                until: {
                    Set(Self.topCards(run)) == Self.singers
                }
            ) {
                try await run.choose("Artist", fromMenuAt: field)
            }

            #expect(albums.sortCriteria.map(\.field) == [.artist])
            #expect(try run.element(named: "Artist", as: .popUpButton) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Remove sort criterion leaves the albums sorted by the others")
    func removeDropsTheCriterion() async throws {
        try await GridWindow.open(.landscape) { run in
            let albums = run.session.albums
            Self.restoreAlbumSort(run)
            albums.setSortCriteria([
                BridgeSortCriterion(field: .artist, direction: .descending),
                BridgeSortCriterion(field: .dateAdded, direction: .descending),
            ])
            try await run.settled("the albums to sort by artist") {
                Set(Self.topCards(run)) == Self.singers
            }
            let remove = try run.middle(of: "Remove sort criterion")

            let over = try await run.overBudget(
                .removeAlbumSortCriterion,
                settling: "the albums to sort by date added",
                until: { Self.newestFirst(run) }
            ) {
                try run.click(at: remove)
            }

            #expect(albums.sortCriteria.map(\.field) == [.dateAdded])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The artists' direction button reverses the artists")
    func directionReversesTheArtists() async throws {
        try await GridWindow.open(.landscape) { run in
            try await showArtists(run)
            #expect(try Self.above("Artist", "Singer", in: run))
            let direction = try run.middle(of: "Ascending")

            let over = try await run.overBudget(
                .reverseArtistSort,
                settling: "the artists to reverse",
                until: {
                    run.session.artists.sortCriteria.first?.direction
                        == .descending
                }
            ) {
                try run.click(at: direction)
            }

            #expect(try Self.above("Singer", "Artist", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Albums in the artists' criterion menu sorts them by album count")
    func fieldMenuSortsArtistsByCount() async throws {
        try await GridWindow.open(.landscape) { run in
            try await showArtists(run)
            let field = try run.middle(of: "Name", as: .popUpButton)

            let over = try await run.overBudget(
                .changeArtistSortField,
                settling: "the artists to sort by album count",
                until: {
                    run.session.artists.sortCriteria.first?.field == .albumCount
                }
            ) {
                try await run.choose("Albums", fromMenuAt: field)
            }

            // Fewest albums first: the guests of one album each, then Singer,
            // then Artist.
            #expect(try Self.above("Guest One", "Singer", in: run))
            #expect(try Self.above("Singer", "Artist", in: run))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func showArtists(_ run: GridWindow) async throws {
        let uiStore = run.target.uiStore
        let artists = run.session.artists
        let criteria = artists.sortCriteria
        run.afterwards { artists.setSortCriteria(criteria) }
        uiStore.setLibraryBrowserMode(.artists)
        try await run.settled("the artists to show") {
            try run.element(named: "Singer", as: .button) != nil
        }
    }

    /// Whether the grid's first cards are the newest albums, newest first.
    /// The library adds its albums in the order of their numbers, but for
    /// Album 40, the oldest; another test of the bundle deletes the newest.
    private static func newestFirst(_ run: GridWindow) -> Bool {
        let top = topCards(run)
        return top.count == 4 && top == top.sorted(by: >)
            && Set(top).isDisjoint(with: singers)
    }

    private static func restoreAlbumSort(_ run: GridWindow) {
        let albums = run.session.albums
        let criteria = albums.sortCriteria
        run.afterwards { albums.setSortCriteria(criteria) }
    }

    /// The titles of the grid's first four cards.
    private static func topCards(_ run: GridWindow) -> [String] {
        Array(
            run.recording.cardRows().flatMap { $0 }.prefix(4).map(\.title)
        )
    }

    /// Whether the row of `first` stands above the row of `second`.
    private static func above(
        _ first: String,
        _ second: String,
        in run: GridWindow
    ) throws -> Bool {
        try run.middle(of: first).y < run.middle(of: second).y
    }
}
