import BaeKit
import BaeKitServices
import FakeCore
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@Suite("AlbumGridCells")
struct AlbumGridCellsTests {
    @MainActor
    @Test("a place whose album has not been read shows a placeholder")
    func unreadPlacesShowPlaceholders() async throws {
        let albums = (0..<100)
            .map { number in
                FakeAlbumPage.album(number: number, tracks: 1, hasCover: false)
            }
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: FakeAppHandle(
                albumRows: albums.map(\.appearance),
                pagesAlbumGrid: true
            )
        ) { run in
            let document = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: AlbumGridDocumentView.self)
            )
            let last: AlbumGridCell.Identity = .placeholder(99)
            #expect(document.slots[last] == nil)
            var unread: CGRect?

            let over = try await run.overBudget(
                .libraryGrid(.scrollAlbumGridToUnreadRows),
                performing: {
                    try await run.scroll(to: .end)
                    let placeholder = try #require(
                        document.slots[last]?.view,
                        "the last place shows nothing before its row is read"
                    )
                    let square = try #require(
                        placeholder.layer?.sublayers?.first
                    )
                    unread = placeholder.convert(square.frame, to: document)
                }
            )

            #expect(document.slots[last] == nil)
            let card = try #require(
                document.cards[.album(albums[99].album.id)]
            )
            #expect(card.convert(card.cover.frame, to: document) == unread)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @MainActor
    @Test("each grouped card reads its title, other artists and year together")
    func groupedCardCredits() async throws {
        let rows = groupedCreditRows
        let handle = FakeAppHandle(
            albumRows: rows,
            browseRows: { list in
                guard case .albumGrid(_, true) = list else {
                    preconditionFailure(
                        "The fixture supplies rows for the grouped album grid."
                    )
                }
                return .albums(rows: rows)
            },
            albumSections: [groupedCreditSection]
        )
        let library = Library(
            handle: handle,
            unanswered: nil,
            bugReporter: .recording()
        )
        let albums = library.albumList([], true)
            .reading(AlbumCardMarks(), AlbumWindowGroups())
        let onScreen = BridgeRowsOnScreen(
            first: 0,
            last: 1,
            keepsTopRow: false
        )
        let read = try albums.view(onScreen).values
        let pulled = Task { try await read.next() }
        try await Wait.until { handle.line.owed == 1 }
        handle.line.handOnNext()
        let delivery = try await pulled.value.window
        try await read.cancel()
        let hosted = try await hostGroupedCreditsGrid(rows: delivery.rows)
        defer { hosted.window.close() }
        let tree = try AccessibilityTree.read(
            of: hosted.window,
            subject: "album credits in a grouped grid"
        )
        let texts = tree.nodes.compactMap {
            node -> (String, AccessibilityTree.Node)? in
            guard case .text(let text) = node.value else { return nil }
            return (text, node)
        }
        let duet = try #require(texts.first { $0.0 == "Duet Album" }?.1)
        let solo = try #require(texts.first { $0.0 == "Solo Album" }?.1)
        let credits = texts.filter { $0.0 == "Artist B" }
        #expect(credits.count == 1)
        let credit = try #require(credits.first?.1)
        #expect(credit.x >= duet.x && credit.x < solo.x)
        #expect(credit.y > duet.y)
        let tileTexts = [
            "Duet Album", "Artist B", "2024", "Solo Album", "2023",
        ]
        #expect(texts.map(\.0).filter(tileTexts.contains) == tileTexts)
        #expect(!texts.contains { $0.0 == "Artist A and Artist B" })
        // No card names the group's artist.
        #expect(!texts.contains { $0.0 == "Artist A" })
        try expectOneHeading(tree.nodes, above: [duet, solo])
    }

    @MainActor
    @Test("A card writes its year in the locale's digits")
    func aCardWritesItsYearInTheLocalesDigits() async throws {
        let album = makeBridgeAlbum(id: "album", title: "Album 1", year: 1990)
        let hosted = try await hostGrid(
            locale: Locale(identifier: "fa"),
            rows: [
                BridgeAlbumAppearance(
                    album: album,
                    primaryReleaseUnplayable: false,
                    displayArtistLine: album.artistLine
                )
            ]
        )
        defer { hosted.window.close() }

        let tile = try #require(
            hosted.host.firstDescendant(ofType: MacAlbumTile.self)
        )
        #expect(tile.year.line?.words == "۱۹۹۰")
        let read =
            try AccessibilityTree.read(
                of: hosted.window,
                subject: "a card's year in Persian"
            )
            .nodes.compactMap(\.textWords)
        #expect(read.contains("۱۹۹۰"), "\(read)")
    }

    @MainActor
    private func hostGroupedCreditsGrid(
        rows: [BridgeAlbumAppearance]
    ) async throws -> HostedAlbumGrid {
        try await hostGrid(sections: [groupedCreditSection], rows: rows)
    }

    /// The grid over `rows`, grouped when there are `sections`, writing in
    /// `locale`.
    @MainActor
    private func hostGrid(
        locale: Locale = .autoupdatingCurrent,
        sections: [BridgeLibraryBrowseSection] = [],
        rows: [BridgeAlbumAppearance]
    ) async throws -> HostedAlbumGrid {
        try await HostedAlbumGrid.host(
            preloaded: true,
            sections: sections,
            rows: rows
        ) { list in
            let shown = AlbumGridSource(list: list, sortCriteria: [])
            return MacAlbumGrid(
                albums: BrowseListSlot(showing: shown),
                showing: shown,
                fullWidth: true,
                selection: AlbumGridSelection(),
                onPlay: { _ in },
                onAddToQueue: { _ in },
                onAddNext: { _ in },
                onDeleteAlbum: { _ in },
                expansionContent: { _, _ in EmptyView() }
            )
            .transaction { $0.disablesAnimations = true }
            .environment(\.albumGridAnimates, false)
            .environment(\.locale, locale)
            .hostedAsMainContent()
        }
    }

    /// One heading above `cards`, which is a button, names the group's artist.
    private func expectOneHeading(
        _ nodes: [AccessibilityTree.Node],
        above cards: [AccessibilityTree.Node]
    ) throws {
        let headings = nodes.filter {
            $0.role == NSAccessibility.Role.button.rawValue
                && $0.description == "Artist A"
        }
        #expect(headings.count == 1)
        let heading = try #require(headings.first)
        #expect(cards.allSatisfy { heading.y < $0.y })
    }

    /// The one artist's group of the grid, which has both albums.
    private var groupedCreditSection: BridgeLibraryBrowseSection {
        .fixture(
            "artist-a",
            title: "Artist A",
            firstPosition: 0,
            albumCount: 2
        )
    }

    private var groupedCreditRows: [BridgeAlbumAppearance] {
        [
            BridgeAlbumAppearance(
                album: makeBridgeAlbum(
                    id: "duet",
                    title: "Duet Album",
                    year: 2024,
                    artistNames: "Artist A and Artist B"
                ),
                primaryReleaseUnplayable: false,
                displayArtistLine: .named("Artist B")
            ),
            BridgeAlbumAppearance(
                album: makeBridgeAlbum(
                    id: "solo",
                    title: "Solo Album",
                    year: 2023,
                    artistNames: "Artist A"
                ),
                primaryReleaseUnplayable: false,
                displayArtistLine: nil
            ),
        ]
    }
}
