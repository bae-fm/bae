import BaeKit
import CoreGraphics
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The person sorts the albums and artists views of a fake library,
/// where several artists have albums, in a window of the running app that
/// shows the Library alone: with the grid's recording for the albums, whose
/// order the grid's cards show, and without it for the artists.
///
/// Spec, §2.1: the grid sorts by title, artist, year or date added, either
/// way; the artist list is sorted by name or album count.
@MainActor
@Suite("Sorting the albums and artists")
struct LibrarySortInteractionTests {
    /// The fixture albums credited to Singer.
    private static let singers: Set = [
        "Album 01", "Album 02", "Album 03", "Album 04",
    ]

    @Test("Artist in a criterion's menu sorts the albums by artist")
    func fieldMenuSortsByArtist() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let albums = run.session.albums
            let field = try run.middle(of: "Date added", as: .popUpButton)
            // The menu takes the Mac's key focus, so the count runs in a key
            // focus scope.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .changeAlbumSortField,
                    settling: "the albums to sort by artist",
                    until: {
                        Set(Self.topCards(run)) == Self.singers
                            && Self.topCards(run, count: 5).last == "Album 20"
                    }
                ) {
                    try await run.choose("Artist", fromMenuAt: field)
                }

                run.expectBrowse(
                    .albumGrid(
                        sort: [.init(field: .artist, direction: .descending)],
                        groupByArtist: false
                    )
                )
                #expect(albums.sortCriteria.map(\.field) == [.artist])
                #expect(
                    try run.element(named: "Artist", as: .popUpButton) != nil
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Remove sort criterion leaves the albums sorted by the others")
    func removeDropsTheCriterion() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let albums = run.session.albums
            try GridWindow.setUpSort(
                [
                    BridgeSortCriterion(field: .artist, direction: .descending),
                    BridgeSortCriterion(
                        field: .dateAdded,
                        direction: .descending
                    ),
                ],
                of: albums
            )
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

            run.expectBrowse(
                .albumGrid(
                    sort: GridLibraryFixture.newestFirst,
                    groupByArtist: false
                )
            )
            #expect(albums.sortCriteria.map(\.field) == [.dateAdded])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A second removal before the first one's list arrives keeps both")
    func aSecondRemovalDuringASaveKeepsTheFirst() async throws {
        try await GridWindow.openFake(.landscape, hosting: .library) { run in
            let albums = run.session.albums
            try GridWindow.setUpSort(
                [
                    BridgeSortCriterion(field: .artist, direction: .descending),
                    BridgeSortCriterion(field: .title, direction: .ascending),
                    BridgeSortCriterion(
                        field: .dateAdded,
                        direction: .descending
                    ),
                ],
                of: albums
            )
            try await run.settled("the albums to sort by artist") {
                Set(Self.topCards(run)) == Self.singers
            }
            let line = try #require(run.fake).line
            try run.click(at: run.middle(of: "Remove sort criterion"))
            try await Wait.untilTaken(window: run.window, fake: line)
            // The grid still shows the list of all three criteria.
            #expect(albums.shown?.sortCriteria.count == 3)
            let remove = try run.middle(of: "Remove sort criterion")

            let over = try await Self.overBudgetOfWhatWaits(
                .removeAlbumSortCriterion,
                in: run,
                settling: "the albums to sort by date added",
                until: { Self.newestFirst(run) }
            ) {
                try run.click(at: remove)
            }

            run.expectBrowse(
                .albumGrid(
                    sort: GridLibraryFixture.newestFirst,
                    groupByArtist: false
                )
            )
            #expect(albums.sortCriteria.map(\.field) == [.dateAdded])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A composers' sort read after the artists show redraws no artists")
    func aSaveOfTheComposersSortLeavesTheArtistsUndrawn() async throws {
        try await openArtists { run in
            let uiStore = run.target.uiStore
            let composers = run.target.libraryBrowseSession.composers
            uiStore.setLibraryBrowserMode(.composers)
            try await run.settled("the composers to show") {
                try run.element(named: "Composer 02", as: .button) != nil
            }
            let line = try #require(run.fake).line
            try run.click(at: run.middle(of: "Ascending"))
            try await Wait.untilTaken(window: run.window, fake: line)
            uiStore.setLibraryBrowserMode(.artists)
            try await Wait.untilTaken(window: run.window, fake: line)
            #expect(
                composers.shown?.sortCriteria.first?.direction == .ascending
            )

            let over = try await Self.overBudgetOfWhatWaits(
                .readComposerSortOverArtists,
                in: run,
                settling: "the composers' new sort to be read",
                until: {
                    composers.shown?.sortCriteria.first?.direction
                        == .descending
                }
            ) {}

            #expect(try run.stands("Artist", above: "Singer"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The artists' direction button reverses the artists")
    func directionReversesTheArtists() async throws {
        try await openArtists { run in
            #expect(try run.stands("Artist", above: "Singer"))
            let direction = try run.middle(of: "Ascending")

            let over = try await run.overBudget(
                .reverseArtistSort,
                settling: "the artists to reverse",
                until: {
                    run.target.libraryBrowseSession.artists.sortCriteria.first?
                        .direction == .descending
                }
            ) {
                try run.click(at: direction)
            }

            run.expectBrowse(
                .artists(sort: [.init(field: .name, direction: .descending)])
            )
            #expect(try run.stands("Singer", above: "Artist"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Albums in the artists' criterion menu sorts them by album count")
    func fieldMenuSortsArtistsByCount() async throws {
        try await openArtists { run in
            let field = try run.middle(of: "Name", as: .popUpButton)
            // The menu takes the Mac's key focus, so the count runs in a key
            // focus scope.
            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .changeArtistSortField,
                    settling: "the artists to sort by album count",
                    until: {
                        run.target.libraryBrowseSession.artists.sortCriteria
                            .first?
                            .field == .albumCount
                    }
                ) {
                    try await run.choose("Albums", fromMenuAt: field)
                }

                // Fewest albums first: the guests of one album each, then Singer,
                // then Artist.
                #expect(try run.stands("Guest One", above: "Singer"))
                run.expectBrowse(
                    .artists(sort: [
                        .init(field: .albumCount, direction: .ascending)
                    ])
                )
                #expect(try run.stands("Singer", above: "Artist"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// `overBudget` of what `perform` does and of the answers the fake owes,
    /// which `overBudget` would hand on before its count starts.
    private static func overBudgetOfWhatWaits(
        _ interaction: baeWorkBudgets.Interaction,
        in run: HarnessWindow,
        settling what: String,
        until shows: @MainActor () throws -> Bool,
        _ perform: @MainActor () throws -> Void
    ) async throws -> [String] {
        let counter = run.viewWork
        try await run.counting("\(interaction)", counter: counter) {
            try perform()
            try await run.settled(what)
        }
        let over = WorkBudgets.overBudget(interaction, counter: counter)
        try await run.settled(what, shows)
        return over
    }

    /// Opens the Library screen alone on the artists, and runs `body` once
    /// it lists them.
    private func openArtists(
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await GridLibraryFixture.openLibrary(showing: .artists) { run in
            try await run.settled("the artists to show") {
                try run.element(named: "Singer", as: .button) != nil
            }
            try await body(run)
        }
    }

    /// Whether the grid's first cards are the newest albums, newest first.
    /// The fixture puts the four highest album numbers first.
    private static func newestFirst(_ run: GridWindow) -> Bool {
        let top = topCards(run)
        return top.count == 4 && top == top.sorted(by: >)
            && Set(top).isDisjoint(with: singers)
    }

    /// The titles of the grid's first cards.
    private static func topCards(_ run: GridWindow, count: Int = 4) -> [String]
    {
        Array(
            run.recording.cardRows().flatMap { $0 }.prefix(count).map(\.title)
        )
    }
}
