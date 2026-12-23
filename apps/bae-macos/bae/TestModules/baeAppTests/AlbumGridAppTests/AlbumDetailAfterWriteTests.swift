import AppKit
import BaeKit
import FakeCore
import Testing

@testable import AlbumGrid
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// A write moves albums around the open one. The list's rows and core's
/// place for the open album's card answer apart, and the fake hands them on
/// in either order.
///
/// Spec, §2.1: the grid draws the detail under the row that its list's rows
/// mark, and keeps drawing the old rows while the rows, their count and
/// core's place come from different states of the library.
@MainActor
@Suite("An open album's detail stands under its card through a write")
struct AlbumDetailAfterWriteTests {
    enum First: String, CaseIterable, CustomTestStringConvertible {
        case place = "AlbumPlaceSubscription"
        case rows = "AlbumsListViewSubscription"

        var testDescription: String {
            switch self {
            case .place: "the place first"
            case .rows: "the rows first"
            }
        }
    }

    private static func pages(_ numbers: Range<Int>) -> [FakeAlbumPage] {
        numbers.map {
            FakeAlbumPage.album(number: $0, tracks: 4, hasCover: false)
        }
    }

    private static func handle(
        _ pages: [FakeAlbumPage],
        pagesGrid: Bool = false
    ) -> FakeAppHandle {
        FakeAppHandle(
            albumRows: pages.map(\.appearance),
            albumPages: pages,
            pagesAlbumGrid: pagesGrid,
            albumChange: .list
        )
    }

    /// The album a write adds, which the test never opens.
    private static var added: BridgeAlbumAppearance {
        pages(90..<91)[0].appearance
    }

    @Test(
        "An album added before the last card of a row",
        arguments: First.allCases
    )
    func anAlbumAddedBeforeTheLastCardOfARow(first: First) async throws {
        let pages = Self.pages(0..<30)
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: Self.handle(pages)
        ) { run in
            let row = run.recording.cardRows()[0]
            let open = try #require(row.last).title
            _ = try await run.click(card: open, then: .open)
            let albums = try #require(run.handle.albumArea)

            albums.changeList(rows: [Self.added] + pages.map(\.appearance))
            try await run.handOn(read: first.rawValue)
            try expectDetail(under: open, in: run)
            try await run.settled("every read of the write to answer")
            try expectDetail(under: open, in: run)
        }
    }

    @Test(
        "An album added before the last group's last card, grouped by artist",
        arguments: First.allCases
    )
    func anAlbumAddedBeforeTheLastGroupsLastCard(first: First) async throws {
        let pages = Self.pages(0..<30)
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: Self.handle(pages)
        ) { run in
            let columns = run.recording.cardRows()[0].count
            // Two groups of one full row each, so that the last card of the
            // last group ends its row and the list.
            let rows = pages.prefix(2 * columns).map(\.appearance)
            func sections(last: Int) -> [BridgeLibraryBrowseSection] {
                Self.artistSections([columns, last])
            }
            let albums = try #require(run.handle.albumArea)
            albums.changeList(rows: rows, sections: sections(last: columns))
            try await run.groupByArtist()
            let open = try #require(rows.last).album.title
            _ = try await run.click(card: open, then: .open)

            var added = rows
            added.insert(Self.added, at: columns)
            albums.changeList(
                rows: added,
                sections: sections(last: columns + 1)
            )
            try await run.handOn(read: first.rawValue)
            try expectDetail(under: open, in: run)
            try await run.settled("every read of the write to answer")
            try expectDetail(under: open, in: run)
        }
    }

    @Test(
        "The open album moves to another artist's group, and on to a third",
        arguments: First.allCases
    )
    func theOpenAlbumMovesToAnotherArtistsGroup(first: First) async throws {
        let pages = Self.pages(0..<30)
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: Self.handle(pages)
        ) { run in
            let columns = run.recording.cardRows()[0].count
            let rows = pages.map(\.appearance)
            // Artists A and B have a full row each, and C the rest.
            func sections(b: Int) -> [BridgeLibraryBrowseSection] {
                Self.artistSections([columns, b, rows.count - columns - b])
            }
            let albums = try #require(run.handle.albumArea)
            albums.changeList(
                rows: rows,
                sections: sections(b: columns)
            )
            try await run.groupByArtist()
            // The heading above the grid has collapsed, and every row the
            // test moves the album to keeps it so.
            try await run.scroll(by: 80)
            let open = rows[columns].album.title
            _ = try await run.click(card: open, then: .open)
            let top = try cardTop(open, in: run)

            /// Writes `moved`, after which the open card stands where it did,
            /// open and with its detail under it.
            @MainActor
            func expectFollows(
                _ moved: [BridgeAlbumAppearance],
                _ sections: [BridgeLibraryBrowseSection]
            ) async throws {
                albums.changeList(rows: moved, sections: sections)
                try await run.handOn(read: first.rawValue)
                try expectOpenCard(open, at: top, in: run)
                try await run.settled("every read of the write to answer")
                try expectOpenCard(open, at: top, in: run)
            }

            // From B to C's second row.
            var moved = rows
            let album = moved.remove(at: columns)
            moved.insert(album, at: 3 * columns)
            try await expectFollows(moved, sections(b: columns - 1))
            // Back to the end of B's row.
            moved.remove(at: 3 * columns)
            moved.insert(album, at: 2 * columns - 1)
            try await expectFollows(moved, sections(b: columns))
        }
    }

    @Test("The open album leaves the loaded rows while its card is in view")
    func theOpenAlbumLeavesTheLoadedRows() async throws {
        let pages = Self.pages(0..<200)
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: Self.handle(pages, pagesGrid: true)
        ) { run in
            let row = run.recording.cardRows()[0]
            try #require(row.count > 3, "\(row.count) cards in a row")
            let open = row[3].title
            _ = try await run.click(card: open, then: .open)
            // The person scrolls, so the grid keeps the row's first card on
            // top and not the one that leaves.
            try await run.scroll(by: 10)
            let albums = try #require(run.handle.albumArea)

            var moved = pages.map(\.appearance)
            let left = moved.remove(at: 3)
            moved.insert(left, at: 150)
            albums.changeList(rows: moved)
            try await run.handOn(read: First.place.rawValue)
            try expectDetail(under: open, in: run)
            try await run.settled("every read of the write to answer")

            #expect(run.recording.card(open) == nil)
            #expect(try #require(run.recording.passes().last).detail == nil)
            #expect(run.target.uiStore.selectedAlbumId == left.album.id)
        }
    }

    /// The groups of artists A, B and C, in that order down the list, with
    /// `counts` albums each.
    private nonisolated static func artistSections(_ counts: [Int])
        -> [BridgeLibraryBrowseSection]
    {
        var first = 0
        return zip(["A", "B", "C"], counts)
            .map { artist, count in
                defer { first += count }
                return .fixture(
                    "artist-\(artist.lowercased())",
                    title: "Artist \(artist)",
                    firstPosition: UInt64(first),
                    albumCount: UInt64(count)
                )
            }
    }

    /// The top of the card titled `title` in the window, as the last pass
    /// draws it.
    private func cardTop(_ title: String, in run: GridWindow) throws -> CGFloat
    {
        let pass = try #require(run.recording.passes().last)
        return try run.slot(of: title, in: pass).minY
    }

    /// Checks that the card titled `title` stands at `top`, as the one open
    /// tile, with the detail under it.
    private func expectOpenCard(
        _ title: String,
        at top: CGFloat,
        in run: GridWindow,
        sourceLocation: SourceLocation = #_sourceLocation
    ) throws {
        let now = try cardTop(title, in: run)
        #expect(
            abs(now - top) < 0.5,
            "the card moved from \(top) to \(now)",
            sourceLocation: sourceLocation
        )
        let content = try #require(run.window.contentView)
        let open = SnapshotTestSupport.descendants(of: content)
            .compactMap { $0 as? MacAlbumTile }
            .filter(\.props.open)
            .map(\.props.title)
        #expect(open == [title], sourceLocation: sourceLocation)
        try expectDetail(under: title, in: run, sourceLocation: sourceLocation)
    }

    /// Checks that the last pass draws the detail in the row right under the
    /// card titled `title`.
    private func expectDetail(
        under title: String,
        in run: GridWindow,
        sourceLocation: SourceLocation = #_sourceLocation
    ) throws {
        let pass = try #require(run.recording.passes().last)
        let card = try run.slot(of: title, in: pass)
        let detail = try #require(
            pass.detail,
            "the pass draws no detail",
            sourceLocation: sourceLocation
        )
        #expect(
            detail.minY >= card.maxY && detail.minY - card.maxY < card.height,
            "the detail at \(detail) is not under the card at \(card)",
            sourceLocation: sourceLocation
        )
    }
}
