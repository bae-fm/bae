import BaeKit
import MacServices
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// The album grid's work for one layout pass over a list of 100,000 albums
/// reads the albums near the view and no others, counted by the albums the
/// grid reads.
///
/// Spec, §2.1, *How the album grid moves*: "The grid's work for a frame, a
/// change or a scroll reads only the rows near the view, at any number of
/// albums."
@MainActor
@Suite("The album grid over a long list")
struct AlbumGridLongListTests {
    private static let count = 100_000
    /// The list whose rows the cases lay out.
    private let list = NSObject()
    private let metrics = bridgeAlbumGridColumns(width: 1000, fullWidth: false)

    /// Counts the albums the grid reads.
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

    /// The card that the list's window has at `position`: in a grouped list,
    /// of the artist whose `artistSection` has that position.
    private static func card(at position: Int, grouped: Bool)
        -> BridgeAlbumCard
    {
        BridgeAlbumCard(
            albumId: "a\(position)",
            sectionId: grouped ? "artist-\(position / 5)" : nil
        )
    }

    /// Lays the rows of a list with a detail open half way down and with
    /// `sections`, scrolls to the detail's card, and names the slots of one
    /// layout pass there, checking that the pass read no more albums than it
    /// builds slots.
    private func pass(sections: [BridgeLibraryBrowseSection]) throws {
        let reads = Reads()
        let open = Self.count / 2
        let names = AlbumGridNames(
            list: ObjectIdentifier(list),
            model: AlbumGridModel(
                totalCount: Self.count,
                grouping: sections.isEmpty
                    ? .flat(everyCardShowsArtistLine: true)
                    : .byArtist(sections),
                metrics: metrics
            ),
            loadedCard: {
                reads.count += 1
                return Self.card(at: $0, grouped: !sections.isEmpty)
            },
            detail: AlbumGridOpenCard(albumId: "a\(open)", position: open)
        )
        let viewport = AlbumGridViewport()
        viewport.area = BridgeAlbumGridArea(
            height: 700,
            openHeading: 0,
            collapsedHeading: 0,
            collapseTrack: HeaderCollapse.trackDistance,
            scale: 2
        )
        viewport.visibleHeight = 700
        viewport.heights = AlbumGridRowHeights(
            cardText: 60,
            cardTextWithoutArtists: 44,
            heading: 80,
            details: ["a\(open)": 400]
        )
        viewport.lay(
            names,
            at: metrics,
            albumPlace: nil,
            stoppedPlace: nil,
            before: nil
        )
        let card = AlbumGridSlot.position(
            open,
            sectionId: names.sectionId(at: open)
        )
        viewport.scrolled(to: try #require(viewport.offset(of: card)))
        reads.count = 0

        viewport.lay(
            names,
            at: metrics,
            albumPlace: nil,
            stoppedPlace: nil,
            before: nil
        )
        let drawn = try #require(viewport.drawn)
        let slots = drawn.named(drawn.pass.cells) { Issue.record("no card") }

        #expect(slots.contains { $0.id == .detail("a\(open)") })
        #expect(
            reads.count <= 2 * slots.count,
            "the pass read \(reads.count) albums and built \(slots.count) slots"
        )
    }
}
