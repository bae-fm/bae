import BaeKit
import Testing

@testable import AlbumGrid
@testable import baeTestSupport

/// The order of the album grid's cells, built from the positions the grid
/// holds, the column count and the open albums. No case opens a window.
@Suite("AlbumGridCells")
struct AlbumGridCellsTests {
    @Test("artist headings and albums start full rows with one open appearance")
    func groupedLayoutRows() throws {
        let sections: [BridgeLibraryBrowseSection] = [
            .fixture(
                "artist-a",
                title: "Artist A",
                firstPosition: 0,
                albumCount: 3
            ),
            .fixture(
                "artist-b",
                title: "Artist B",
                firstPosition: 3,
                albumCount: 2
            ),
        ]
        let ids = ["shared", "a", "b", "shared", "c"]
        for columns in 1...5 {
            let cells = AlbumGridLayout(
                totalCount: 5,
                sections: sections,
                everyCardShowsArtistLine: true,
                columnCount: columns,
                idAt: { ids[$0] },
                open: AlbumGridOpenCard(albumId: "shared", position: 3)
            )
            let headings = cells.indices.filter {
                if case .heading = cells[$0] { return true }
                return false
            }
            #expect(headings.count == 2)
            #expect(headings.allSatisfy { $0 % columns == 0 })
            #expect(
                cells.filter {
                    if case .detail = $0 { return true }
                    return false
                }
                .count == 1
            )
            #expect(
                cells.filter {
                    if case .album = $0 { return true }
                    return false
                }
                .count == 5
            )
            #expect(Set(cells.map(\.id)).count == cells.count)
            let detail = try #require(
                cells.firstIndex(of: .detail(albumId: "shared"))
            )
            #expect(detail % columns == 0)
            // The detail opens in the second artist's group, under the card
            // opened there.
            let second = try #require(
                cells.firstIndex { $0.id == .heading("artist-b") }
            )
            #expect(detail > second)
        }
    }

    @Test("a collaboration has a distinct card identity in each artist grid")
    func collaborationIdentities() {
        let idAt: (Int) -> String? = { _ in "shared" }
        let open = AlbumGridOpenCard(albumId: "shared", position: 1)
        let first = AlbumGridCells(
            positions: 0..<1,
            columnCount: 2,
            idAt: idAt,
            open: open,
            sectionId: "artist-a"
        )
        let second = AlbumGridCells(
            positions: 1..<2,
            columnCount: 2,
            idAt: idAt,
            open: open,
            sectionId: "artist-b"
        )
        #expect(first[0].id == .album("shared", sectionId: "artist-a"))
        #expect(second[0].id == .album("shared", sectionId: "artist-b"))
        #expect(first[0].id != second[0].id)
        #expect(!first.contains(.detail(albumId: "shared")))
        #expect(second.contains(.detail(albumId: "shared")))
    }

    @Test("artist grids place expansion relative to their own first album")
    func expansionInArtistSection() {
        let cells = AlbumGridCells(
            positions: 5..<9,
            columnCount: 3,
            idAt: loaded(0..<12),
            open: open(8)
        )
        #expect(
            Array(cells.prefix(4)) == [
                .album(position: 5, albumId: "a5"),
                .album(position: 6, albumId: "a6"),
                .album(position: 7, albumId: "a7"),
                .album(position: 8, albumId: "a8"),
            ]
        )
        #expect(cells.firstIndex(of: .detail(albumId: "a8")) == 6)
        #expect(cells.count == 9)
        let other = AlbumGridCells(
            positions: 9..<12,
            columnCount: 3,
            idAt: loaded(0..<12),
            open: open(8)
        )
        #expect(other.count == 3)
    }
}

extension AlbumGridCellsTests {
    /// Albums "a0", "a1", … at their own positions, held at `positions`.
    private func loaded(_ positions: Range<Int>) -> (Int) -> String? {
        { positions.contains($0) ? "a\($0)" : nil }
    }

    /// The card of album "a`position`", opened at its position.
    private func open(_ position: Int) -> AlbumGridOpenCard {
        AlbumGridOpenCard(albumId: "a\(position)", position: position)
    }

    private func ids(_ cells: AlbumGridCells) -> [AlbumGridCell.Identity] {
        cells.map(\.id)
    }

    @Test("every position in order: loaded ones as albums, the rest waiting")
    func positionsInOrder() {
        let cells = AlbumGridCells(
            positions: 0..<5,
            columnCount: 3,
            idAt: loaded(0..<3),
            open: nil
        )
        #expect(
            Array(cells) == [
                .album(position: 0, albumId: "a0"),
                .album(position: 1, albumId: "a1"),
                .album(position: 2, albumId: "a2"),
                .placeholder(position: 3),
                .placeholder(position: 4),
            ]
        )
    }

    @Test("the open album's detail takes the whole row under its row")
    func detailTakesTheNextRow() {
        let cells = AlbumGridCells(
            positions: 0..<7,
            columnCount: 3,
            idAt: loaded(0..<7),
            open: open(4)
        )
        #expect(
            Array(cells) == [
                .album(position: 0, albumId: "a0"),
                .album(position: 1, albumId: "a1"),
                .album(position: 2, albumId: "a2"),
                .album(position: 3, albumId: "a3"),
                .album(position: 4, albumId: "a4"),
                .album(position: 5, albumId: "a5"),
                .detail(albumId: "a4"),
                .filler(albumId: "a4", index: 1),
                .filler(albumId: "a4", index: 2),
                .album(position: 6, albumId: "a6"),
            ]
        )
    }

    @Test("an open album in a short last row gets that row completed first")
    func detailAfterShortLastRow() {
        let cells = AlbumGridCells(
            positions: 0..<5,
            columnCount: 3,
            idAt: loaded(0..<5),
            open: open(4)
        )
        #expect(
            Array(cells.dropFirst(5)) == [
                .filler(albumId: "a4", index: 0),
                .detail(albumId: "a4"),
                .filler(albumId: "a4", index: 2),
                .filler(albumId: "a4", index: 3),
            ]
        )
        // The detail starts a row.
        #expect(
            cells.firstIndex(of: .detail(albumId: "a4")).map { $0 % 3 } == 0
        )
    }

    @Test("a new column count moves albums without changing who they are")
    func columnCountKeepsIdentity() {
        let four = AlbumGridCells(
            positions: 0..<10,
            columnCount: 4,
            idAt: loaded(0..<10),
            open: open(5)
        )
        let three = AlbumGridCells(
            positions: 0..<10,
            columnCount: 3,
            idAt: loaded(0..<10),
            open: open(5)
        )
        let albums: (AlbumGridCells) -> [AlbumGridCell.Identity] = { cells in
            cells.map(\.id)
                .filter {
                    if case .album = $0 { return true }
                    return false
                }
        }
        #expect(albums(four) == albums(three))
        #expect(four.contains(.detail(albumId: "a5")))
        #expect(three.contains(.detail(albumId: "a5")))
        // Four columns put the detail after position 7, three after 5.
        #expect(four.firstIndex(of: .detail(albumId: "a5")) == 8)
        #expect(three.firstIndex(of: .detail(albumId: "a5")) == 6)
    }

    @Test(
        "an open card the window does not hold opens its detail under its row"
    )
    func unloadedOpenCardOpensItsDetail() {
        let cells = AlbumGridCells(
            positions: 0..<6,
            columnCount: 3,
            idAt: loaded(0..<3),
            open: AlbumGridOpenCard(albumId: "elsewhere", position: 4)
        )
        #expect(cells.count == 9)
        #expect(cells.firstIndex(of: .detail(albumId: "elsewhere")) == 6)
        #expect(cells[4] == .placeholder(position: 4))
    }

    @Test("positions past the total are not shown")
    func loadedPastTotalIgnored() {
        let cells = AlbumGridCells(
            positions: 0..<2,
            columnCount: 2,
            idAt: loaded(0..<4),
            open: open(3)
        )
        #expect(
            Array(cells) == [
                .album(position: 0, albumId: "a0"),
                .album(position: 1, albumId: "a1"),
            ]
        )
    }

    @Test("slot identities are unique with a detail open at any column count")
    func identitiesUnique() {
        for columns in 1...6 {
            for open in 0..<9 {
                let cells = AlbumGridCells(
                    positions: 0..<9,
                    columnCount: columns,
                    idAt: loaded(0..<9),
                    open: self.open(open)
                )
                #expect(Set(ids(cells)).count == cells.count)
                let detail = cells.firstIndex(of: .detail(albumId: "a\(open)"))
                #expect(detail.map { $0 % columns } == 0)
            }
        }
    }

    @Test(
        "opening another album of the same row keeps the detail's slot where it is, showing the new album"
    )
    func sameRowSwapKeepsTheDetailSlot() {
        let before = AlbumGridCells(
            positions: 0..<9,
            columnCount: 3,
            idAt: loaded(0..<9),
            open: open(3)
        )
        // The open detail closes as the next album's opens, in its row.
        let during = AlbumGridCells(
            positions: 0..<9,
            columnCount: 3,
            idAt: loaded(0..<9),
            opens: [open(3), open(5)]
        )
        let index = before.firstIndex(of: .detail(albumId: "a3"))
        #expect(index != nil)
        #expect(during.firstIndex(of: .detail(albumId: "a5")) == index)
        #expect(!during.contains(.detail(albumId: "a3")))
        // The slot keeps the name it had.
        #expect(index.flatMap { during.detailKey(at: $0) } == "a3")
        #expect(during.count == before.count)
    }

    @Test(
        "opening an album of another row holds both details, each with its own slot"
    )
    func otherRowSwapHoldsTwoDetails() {
        let during = AlbumGridCells(
            positions: 0..<9,
            columnCount: 3,
            idAt: loaded(0..<9),
            opens: [open(1), open(7)]
        )
        let old = during.firstIndex(of: .detail(albumId: "a1"))
        let new = during.firstIndex(of: .detail(albumId: "a7"))
        #expect(old != nil && new != nil && old != new)
        #expect(old.flatMap { during.detailKey(at: $0) } == "a1")
        #expect(new.flatMap { during.detailKey(at: $0) } == "a7")
    }
}
