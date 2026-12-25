import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// What the grid keeps on top at a width whose content ends before the scroll
/// reaches the slot it kept, and when the width comes back.
@MainActor
@Suite("The grid at a width that stops it short")
struct AlbumGridStoppedShortTests {
    @Test("a width that the end stops short gives the place back as it returns")
    func widthThatStopsShortReturns() throws {
        let grid = try stoppedShort()
        #expect(
            grid.viewport.anchor?.shows != grid.left.anchor?.shows,
            "the narrow width reached the slot on top"
        )
        // Core places the card on top where it stands.
        grid.pass(at: grid.other, placing: grid.viewport.anchor)

        grid.pass(at: grid.home)
        #expect(grid.viewport.state == grid.left)
    }

    @Test("a width change while the grid waits keeps the place")
    func aWidthChangeWhileTheGridWaitsKeepsThePlace() throws {
        let grid = try leftAtEnd()
        let card = try #require(grid.left.anchor?.shows.card)

        // The list's window says that the card has left its position.
        grid.pass(
            at: grid.other,
            anchorMark: AlbumGridAnchorMark(
                card: card,
                window: BridgeAlbumGridWindowMark(
                    start: 0,
                    rowCount: UInt64(grid.count),
                    row: nil
                )
            )
        )
        try #require(grid.viewport.anchor == grid.left.anchor)

        grid.pass(at: grid.other, placing: grid.left.anchor)
        try #require(grid.viewport.anchor?.shows != grid.left.anchor?.shows)
        #expect(grid.viewport.state.stoppedShortOf == grid.left.anchor)

        grid.pass(at: grid.home)
        #expect(grid.viewport.state == grid.left)
    }

    @Test("a place whose row the list has not loaded is given back")
    func anUnloadedRowGivesThePlaceBack() throws {
        let grid = try stoppedShort()

        grid.pass(at: grid.home) { _ in nil }
        #expect(grid.viewport.state == grid.left)
    }

    @Test("a scroll at the width that stopped short keeps its own place")
    func scrollAfterAStopKeepsItsPlace() throws {
        let grid = try stoppedShort()
        grid.viewport.scrolled(to: grid.viewport.state.offset - 1_000)
        let scrolled = try #require(grid.viewport.anchor)

        grid.pass(at: grid.home)
        #expect(grid.viewport.anchor == scrolled)
    }

    @Test("an album that moved in the list is given back where core places it")
    func aMovedAlbumComesBackWhereItIs() async throws {
        let grid = try stoppedShort()
        let left = try #require(grid.left.anchor)
        let card = try #require(left.shows.card)
        let columns = Int(grid.home.columns)
        let source = AlbumGridSource(
            list: .preview(albums: []),
            sortCriteria: []
        )
        let lists = AlbumGridLists()
        let place = BridgeAlbumPlace(position: UInt64(columns), sectionId: nil)
        lists.keep(grid.viewport.state)
        let follow = Task {
            await lists.followStopped(
                in: source,
                library: Library(albumPlaceReads: { _, albumId, _, _ in
                    .fixed(albumId == card.albumId ? place : nil)
                }),
                showError: { Issue.record($0) }
            )
        }
        defer { follow.cancel() }
        try await Wait.until {
            lists.stoppedPlace(of: source, in: grid.viewport) != nil
        }

        grid.pass(
            at: grid.home,
            stopped: lists.stoppedPlace(of: source, in: grid.viewport)
        )
        #expect(
            grid.viewport.anchor
                == AlbumGridAnchor(
                    shows: .album(
                        albumId: card.albumId,
                        position: columns,
                        sectionId: nil
                    ),
                    delta: left.delta
                )
        )
    }

    @Test("an album that left the list gives no place back")
    func anAlbumThatLeftGivesNoPlaceBack() throws {
        let grid = try stoppedShort()
        let stopped = try #require(grid.viewport.anchor)

        grid.pass(at: grid.home, stopped: .some(nil))
        #expect(grid.viewport.anchor == stopped)
    }

    @Test(
        "the album on top leaving the list keeps the place for a wider grid",
        arguments: [false, true]
    )
    func theAlbumOnTopLeavingKeepsThePlace(sidePane: Bool) throws {
        let grid = try stoppedShort()
        // Core places the album on top nowhere.
        grid.viewport.albumOnTopLeft()

        if sidePane {
            grid.viewport.paneMoves()
        }
        else {
            grid.viewport.widthMoves(sidePane: false)
        }
        grid.pass(at: grid.home)
        #expect(grid.viewport.state == grid.left)
    }

    @Test("albums leaving the end of the list keep the place")
    func albumsLeavingTheEndKeepThePlace() throws {
        var grid = try stoppedShort()
        let offset = grid.viewport.state.offset

        grid.count -= Int(grid.other.columns)
        grid.pass(at: grid.other)
        try #require(grid.viewport.state.offset < offset)
        #expect(grid.viewport.state.stoppedShortOf == grid.left.anchor)
    }

    @Test(
        "a grid that a width stopped at its top forgets the place in a new list"
    )
    func aNewListForgetsThePlace() throws {
        // The content fits the view in the wide columns.
        let grid = try leftAtEnd(
            rows: 1,
            home: bridgeAlbumGridColumns(width: 480, fullWidth: false),
            other: bridgeAlbumGridColumns(width: 900, fullWidth: false)
        )
        grid.pass(at: grid.other)
        try #require(grid.left.offset > 0)
        try #require(grid.viewport.isAtTop && grid.viewport.anchor == nil)

        grid.viewport.leavesList()
        grid.pass(at: grid.home)
        #expect(grid.viewport.isAtTop)
        #expect(grid.viewport.anchor == nil)
    }

    @Test("a width change before a new order gives no place back")
    func aWidthChangeBeforeANewOrderGivesNoPlaceBack() throws {
        // The narrow width stops the grid short while it draws the old order.
        var grid = try stoppedShort()
        try grid.drawNewOrder { $0 }
        grid.pass(at: grid.other)
        let top = try #require(grid.viewport.anchor?.shows.card?.albumId)
        let stood = try grid.screenTop(of: top)

        grid.pass(at: grid.home)
        #expect(try grid.screenTop(of: top) == stood)
    }

    @Test("a new column count drawn with a new order gives no place back")
    func aNewColumnCountDrawnWithANewOrderGivesNoPlaceBack() throws {
        var grid = try leftAtEnd()
        // The first card stays on top, and the new order lists it last.
        grid.pass(at: grid.other)
        grid.viewport.scrolled(to: 40)
        let first = try #require(grid.viewport.anchor?.shows.card?.albumId)
        try #require(first == "a0")
        let last = grid.count - 1
        try grid.drawNewOrder { $0 == last ? 0 : $0 + 1 }
        grid.pass(at: grid.home)
        let stood = try grid.screenTop(of: first)

        // A view shorter than a card has room to scroll past that card's top.
        grid.resize(height: 200)
        grid.pass(at: grid.other)
        #expect(try grid.screenTop(of: first) == stood)
    }

    @Test("albums arriving at the end leave the rows where they are")
    func albumsArrivingAtTheEndLeaveTheRowsWhereTheyAre() throws {
        var grid = try stoppedShort()
        let top = try #require(grid.viewport.anchor?.shows.card?.albumId)
        let stood = try grid.screenTop(of: top)

        grid.count += 2 * Int(grid.home.columns)
        grid.pass(at: grid.other)
        #expect(try grid.screenTop(of: top) == stood)

        grid.pass(at: grid.home)
        #expect(grid.viewport.state == grid.left)
    }

    @Test("albums arriving after others left leave the rows where they are")
    func albumsArrivingAfterOthersLeftLeaveTheRowsWhereTheyAre() throws {
        var grid = try leftAtEnd()
        // The first card of the row above the last is on top, and stays in the
        // list without the three after it.
        let position = grid.count - 1 - Int(grid.home.columns)
        let slot = AlbumGridSlot.position(position)
        grid.viewport.scrolled(
            to: try #require(grid.viewport.offset(of: slot, delta: 10))
        )
        let top = "a\(position)"
        try #require(grid.viewport.anchor?.shows.card?.albumId == top)
        let offset = grid.viewport.state.offset

        grid.count = position + 1
        grid.pass(at: grid.home)
        try #require(grid.viewport.state.offset < offset)
        let stood = try grid.screenTop(of: top)

        grid.count = position + 1 + Int(grid.home.columns)
        grid.pass(at: grid.home)
        #expect(try grid.screenTop(of: top) == stood)
    }

    /// A grid left at its end, then laid out in columns so narrow that the
    /// end stops the scroll short of the card on top.
    private func stoppedShort() throws -> PassedGrid {
        let grid = try leftAtEnd()
        grid.pass(at: grid.other)
        return grid
    }

    /// A grid whose last row has one card, scrolled to its end in the wide
    /// columns with more than half of the row above that one scrolled past.
    private func leftAtEnd() throws -> PassedGrid {
        try leftAtEnd(
            rows: 20,
            home: bridgeAlbumGridColumns(width: 900, fullWidth: false),
            other: bridgeAlbumGridColumns(width: 480, fullWidth: false)
        )
    }

    /// A grid of `rows` full rows of the wider columns and one card more,
    /// scrolled to its end in the columns `home`.
    private func leftAtEnd(
        rows: Int,
        home: BridgeAlbumGridMetrics,
        other: BridgeAlbumGridMetrics
    ) throws -> PassedGrid {
        let row = home.cardWidth + 60
        let height = row * 1.45 + ThemeSpace.page
        let viewport = AlbumGridViewport()
        viewport.area = BridgeAlbumGridArea(
            height: height,
            openHeading: 0,
            collapsedHeading: 0,
            collapseTrack: HeaderCollapse.trackDistance,
            scale: 2
        )
        viewport.heights = AlbumGridRowHeights(
            cardText: 60,
            cardTextWithoutArtists: 44
        )
        let document = NSView()
        let scrollView = NSScrollView(
            frame: CGRect(x: 0, y: 0, width: 900, height: height)
        )
        scrollView.documentView = document
        var grid = PassedGrid(
            viewport: viewport,
            scrollView: scrollView,
            document: document,
            count: rows * Int(max(home.columns, other.columns)) + 1,
            home: home,
            other: other
        )
        grid.pass(at: home)
        let end = try #require(viewport.drawn).laid.settle(offset: 100_000)
        viewport.scrolled(to: end.offset)
        grid.left = viewport.state
        return grid
    }
}

/// A grid that runs layout passes: its viewport over the scroll view they
/// place, and the scroll the person left it at.
@MainActor
private struct PassedGrid {
    let viewport: AlbumGridViewport
    let scrollView: NSScrollView
    let document: NSView
    var count: Int
    /// The list whose rows the grid lays out.
    private var list = NSObject()
    /// The columns of the width the person left the grid at.
    let home: BridgeAlbumGridMetrics
    /// The columns of the other width the grid goes to.
    let other: BridgeAlbumGridMetrics
    var left = AlbumGridScrollState()
    /// The number of the album that the list's order puts at each position.
    private var album: (Int) -> Int = { $0 }

    /// How far below the view's top the card of the album `albumId` stands.
    func screenTop(of albumId: String) throws -> CGFloat {
        let drawn = try #require(viewport.drawn)
        let position = try #require(
            (0..<count).first { "a\(album($0))" == albumId }
        )
        let frame = try #require(drawn.frame(of: .position(position)))
        return frame.minY - viewport.state.offset
    }

    /// Gives the grid a view `height` high.
    func resize(height: CGFloat) {
        viewport.area?.height = height
        scrollView.setFrameSize(NSSize(width: 900, height: height))
    }

    /// Takes the grid to a list whose order puts `album(position)` at each
    /// position, with the card on top still on top, as its list switch does.
    mutating func drawNewOrder(_ album: @escaping (Int) -> Int) throws {
        let held = try #require(viewport.held)
        let card = try #require(held.shows.card)
        let position = try #require(
            (0..<count).first { "a\(album($0))" == card.albumId }
        )
        self.album = album
        list = NSObject()
        viewport.leavesList()
        viewport.carryAnchor(
            to: .album(
                albumId: card.albumId,
                position: position,
                sectionId: nil
            ),
            delta: held.delta
        )
        viewport.inputArrived()
    }

    /// Runs a layout pass at `metrics`, with the card `loadedCard` at each
    /// position, or the card of the list's order when nil; core's place of the
    /// card that `kept` keeps; its answer `stopped` for the card that the
    /// columns stopped short of; and the list's `anchorMark` of the card on
    /// top.
    func pass(
        at metrics: BridgeAlbumGridMetrics,
        placing kept: AlbumGridAnchor? = nil,
        stopped: BridgeAlbumPlace?? = nil,
        anchorMark: AlbumGridAnchorMark? = nil,
        loadedCard: ((Int) -> BridgeAlbumCard?)? = nil
    ) {
        let album = self.album
        var names = AlbumGridNames(
            list: ObjectIdentifier(list),
            model: AlbumGridModel(
                totalCount: count,
                grouping: .flat(everyCardShowsArtistLine: true),
                metrics: metrics
            ),
            loadedCard: loadedCard ?? {
                BridgeAlbumCard(albumId: "a\(album($0))", sectionId: nil)
            },
            detail: nil
        )
        names.anchorMark = anchorMark
        viewport.lay(
            names,
            at: metrics,
            albumPlace: kept.flatMap { kept in
                guard case .album(_, let position, let sectionId) = kept.shows,
                    let card = kept.shows.card
                else { return nil }
                return (
                    card,
                    BridgeAlbumPlace(
                        position: UInt64(position),
                        sectionId: sectionId
                    )
                )
            },
            stoppedPlace: stopped,
            before: nil
        )
        viewport.layoutPass(
            scrollView: scrollView,
            document: document,
            metrics: metrics,
            placeHeading: { _ in AlbumGridHeadingPlace(collapse: 0, inset: 0) },
            placeSlots: { _ in }
        )
    }
}
