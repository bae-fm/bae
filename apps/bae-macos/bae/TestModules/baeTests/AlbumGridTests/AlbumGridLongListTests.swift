import BaeKit
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// The album grid's work for one layout pass over a list of 100,000 albums
/// reads the albums near the view and no others, counted by the albums the
/// layout reads.
///
/// Spec, §2.1, *How the album grid moves*: "The grid's work for a frame, a
/// change or a scroll reads only the rows near the view, at any number of
/// albums."
@MainActor
@Suite("The album grid over a long list")
struct AlbumGridLongListTests {
    private static let count = 100_000
    private let metrics = AlbumGridMetrics(width: 1000, fullWidth: false)

    /// Counts the albums a layout reads.
    private final class Reads {
        var count = 0
    }

    @Test("a pass over a flat list reads only the albums near the view")
    func flatPass() throws {
        try pass(sections: [])
    }

    @Test(
        "a pass over a list grouped by artist reads only the albums near the view"
    )
    func groupedPass() throws {
        // Twenty thousand artists of five albums each, where one card in
        // seven shows an artist line.
        let sections: [BridgeLibraryBrowseSection] = (0..<(Self.count / 5))
            .map(Self.artistSection)
        try pass(sections: sections)
    }

    /// Artist `index`'s section: five albums from position `index * 5`, of
    /// which card `card` shows an artist line when `card + index` is a
    /// multiple of seven.
    private static func artistSection(
        _ index: Int
    ) -> BridgeLibraryBrowseSection {
        let artistLines: [Bool] = (0..<5)
            .map { (card: Int) -> Bool in
                (card + index) % 7 == 0
            }
        return BridgeLibraryBrowseSection.fixture(
            "artist-\(index)",
            title: "Artist \(index)",
            firstPosition: UInt64(index * 5),
            albumCount: 5,
            artistLines: artistLines
        )
    }

    /// Lays the rows of a list with a detail open half way down and with
    /// `sections`, scrolls to the detail and builds the slots in view, as
    /// one layout pass does, and checks that it read no more albums than it
    /// builds slots.
    private func pass(sections: [BridgeLibraryBrowseSection]) throws {
        let reads = Reads()
        let open = Self.count / 2
        let sectionId = sections.isEmpty ? nil : sections[open / 5].id
        let layout = AlbumGridLayout(
            totalCount: Self.count,
            sections: sections,
            everyCardShowsArtistLine: sections.isEmpty,
            columnCount: metrics.columnCount,
            idAt: {
                reads.count += 1
                return "a\($0)"
            },
            opens: [AlbumGridOpenCard(albumId: "a\(open)", position: open)]
        )
        let detail = try #require(
            layout.index(of: .detail(albumId: "a\(open)"))
        )
        let card = try #require(
            layout.index(of: .position(open, sectionId: sectionId))
        )
        reads.count = 0

        let rows = try #require(
            AlbumGridRows(
                fit: AlbumGridFit(metrics: metrics) { _ in layout },
                heights: AlbumGridRowHeights(
                    cardText: 60,
                    cardTextWithoutArtists: 44,
                    heading: 80,
                    details: ["a\(open)": 400]
                )
            )
        )
        let viewport = AlbumGridViewport()
        viewport.area = AlbumGridArea(
            height: 700,
            openHeading: 0,
            collapsedHeading: 0,
            scale: 2
        )
        viewport.visibleHeight = 700
        viewport.lay(rows, of: layout, albumPlace: nil)
        viewport.scrolled(
            to: try #require(rows.offset(ofSlot: card, delta: 0))
        )
        let placed = try #require(viewport.placed())
        let slots = rows.slots(of: layout, in: placed.builtSpan)

        #expect(slots.contains { $0.id == .detail("a\(open)") })
        #expect(rows.top(ofSlot: detail) ?? 0 > 0)
        #expect(
            reads.count <= 2 * slots.count,
            "the pass read \(reads.count) albums and built \(slots.count) slots"
        )
    }
}
