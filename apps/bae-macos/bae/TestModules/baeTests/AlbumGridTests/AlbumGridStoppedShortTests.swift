import AppKit
import BaeKit
import MacServices
import SwiftUI
import Testing

@testable import AlbumGrid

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
        grid.pass(at: grid.narrow, placing: grid.viewport.anchor)

        grid.pass(at: grid.wide)
        #expect(grid.viewport.state == grid.left)
    }

    @Test("a scroll at the width that stopped short keeps its own place")
    func scrollAfterAStopKeepsItsPlace() throws {
        let grid = try stoppedShort()
        grid.viewport.scrolled(to: grid.viewport.state.offset - 1_000)
        let scrolled = try #require(grid.viewport.anchor)

        grid.pass(at: grid.wide)
        #expect(grid.viewport.anchor == scrolled)
    }

    @Test("a place whose album has moved in the list is not given back")
    func aMovedAlbumGivesNoPlaceBack() throws {
        let grid = try stoppedShort()
        let stopped = try #require(grid.viewport.anchor)

        grid.pass(at: grid.wide) { $0 == grid.count - 1 ? "new" : "a\($0)" }
        #expect(grid.viewport.anchor == stopped)
    }

    /// A grid whose last row has one card, scrolled to its end with more than
    /// half of the row above that one scrolled past, then laid out in columns
    /// so narrow that the end stops the scroll short of that card's place.
    private func stoppedShort() throws -> PassedGrid {
        let wide = bridgeAlbumGridColumns(width: 900, fullWidth: false)
        let row = wide.cardWidth + 60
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
            count: 20 * Int(wide.columns) + 1,
            wide: wide
        )
        grid.pass(at: wide)
        let end = try #require(viewport.drawn).laid.settle(offset: 100_000)
        viewport.scrolled(to: end.offset)
        grid.left = viewport.state
        grid.pass(at: grid.narrow)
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
    let count: Int
    /// The columns of the width the person left the grid at.
    let wide: BridgeAlbumGridMetrics
    let narrow = bridgeAlbumGridColumns(width: 480, fullWidth: false)
    var left = AlbumGridScrollState()

    /// Runs a layout pass at `metrics`, with the album `idAt` at each
    /// position, and core's place of the card that `kept` keeps.
    func pass(
        at metrics: BridgeAlbumGridMetrics,
        placing kept: AlbumGridAnchor? = nil,
        idAt: @escaping (Int) -> String? = { "a\($0)" }
    ) {
        viewport.lay(
            AlbumGridNames(
                model: AlbumGridModel(
                    totalCount: count,
                    grouping: .flat(everyCardShowsArtistLine: true),
                    metrics: metrics
                ),
                idAt: idAt,
                detail: nil
            ),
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
