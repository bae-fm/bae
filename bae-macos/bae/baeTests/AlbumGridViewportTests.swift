import BaeKit
import SwiftUI
import Testing

@testable import bae

/// Where a reveal's track row scrolls to.
@MainActor
@Suite("PlacedTrackRow")
struct PlacedTrackRowTests {
    @Test("a row in full view needs no scroll")
    func rowInViewStays() {
        #expect(
            placedRow(CGRect(x: 0, y: 1000, width: 300, height: 40))
                .scrollOffset
                == nil
        )
        #expect(
            placedRow(CGRect(x: 0, y: 1660, width: 300, height: 40))
                .scrollOffset
                == nil
        )
    }

    @Test("a track target does not depend on when the scroll offset arrives")
    func rowTargetIndependentOfScrollDelivery() {
        let viewport = AlbumGridViewport()
        let frame = CGRect(x: 16, y: 19818, width: 1148, height: 40)
        let row = PlacedTrackRow(
            trackId: "t1",
            frame: frame,
            scroll: AlbumGridScroll(
                offset: 18392,
                visibleHeight: 720,
                offsets: 0...36290
            )
        )
        #expect(!viewport.placeRevealedRow(row))
        for offset: CGFloat in [0, 18392] {
            viewport.setScroll(
                AlbumGridScroll(
                    offset: offset,
                    visibleHeight: 720,
                    offsets: 0...36290
                )
            )
            #expect(viewport.revealedRow(of: "t1")?.scrollOffset == 19478)
        }
    }

    @Test("a row below or above the visible area is scrolled to its middle")
    func rowOutOfViewCentred() {
        // Partly under the bottom edge: its middle, 1000 + 690, goes to 350.
        #expect(
            placedRow(CGRect(x: 0, y: 1670, width: 300, height: 40))
                .scrollOffset
                == 1340
        )
        // Wholly above the top.
        #expect(
            placedRow(
                CGRect(x: 0, y: 500, width: 300, height: 40)
            )
            .scrollOffset
                == 170
        )
    }

    @Test("the scroll stays inside the content")
    func targetClamped() {
        #expect(
            placedRow(
                CGRect(x: 0, y: 0, width: 300, height: 40)
            )
            .scrollOffset
                == 0
        )
        #expect(
            placedRow(
                CGRect(x: 0, y: 4980, width: 300, height: 40)
            )
            .scrollOffset
                == 4300
        )
    }

    @Test("a view the scroll already shows as far as it can stays")
    func viewShownAsFarAsItGoesStays() {
        // Taller than the visible area, with its top already on top.
        #expect(
            placedRow(CGRect(x: 0, y: 1000, width: 300, height: 900))
                .scrollOffset
                == nil
        )
    }

    @Test("a view taller than the visible area goes to the top")
    func tallViewToTop() {
        #expect(
            placedRow(
                CGRect(x: 0, y: 1200, width: 300, height: 900)
            )
            .scrollOffset
                == 1200
        )
    }
}

/// A reveal's scroll to its album, and when it comes to rest there.
@MainActor
@Suite("AlbumGridViewport revealing")
struct AlbumGridViewportRevealTests {
    @Test("a revealed row counts for its own track, and once at the album")
    func revealedRowByTrack() {
        let viewport = scrolled()
        let row = placedRow(CGRect(x: 0, y: 1900, width: 300, height: 40))
        #expect(!viewport.placeRevealedRow(row))
        #expect(viewport.revealedRow(of: "t1") == row)
        #expect(viewport.revealedRow(of: "t2") == nil)
        // Laid out on the way to the album, it waits for the scroll to stand
        // at the album.
        #expect(!viewport.revealScrolls(to: 1400))
        #expect(viewport.revealedRow(of: "t1", arrived: true) == nil)
        viewport.setScroll(
            AlbumGridScroll(offset: 1400, visibleHeight: 700, offsets: 0...4300)
        )
        #expect(viewport.revealArrivedInPlace())
        #expect(viewport.revealedRow(of: "t1", arrived: true) == row)

        #expect(!viewport.placeRevealedRow(nil))
        #expect(viewport.revealedRow(of: "t1") == nil)
    }

    @Test("a row shown ends the reveal's scroll, and a new one starts over")
    func shownRowEndsRevealScroll() {
        let viewport = scrolled()
        let row = placedRow(CGRect(x: 0, y: 1100, width: 300, height: 40))
        #expect(!viewport.placeRevealedRow(row))
        #expect(viewport.revealScrolls(to: 1000))
        #expect(viewport.revealedRow(of: "t1", arrived: true) == row)

        viewport.endRevealScroll()
        #expect(viewport.revealedRow(of: "t1", arrived: true) == nil)
        #expect(!viewport.revealArrivedInPlace())

        #expect(viewport.revealScrolls(to: 1000))
        #expect(viewport.revealedRow(of: "t1", arrived: true) == row)
    }

    @Test("a reveal arrives once the scroll view comes to rest on its album")
    func revealArrivesWhenScrollEnds() {
        let viewport = scrolled()
        #expect(!viewport.revealScrolls(to: 1400))
        #expect(!viewport.setPhase(.decelerating))
        // At the album while the scroll view still moves.
        viewport.setScroll(
            AlbumGridScroll(offset: 1400, visibleHeight: 700, offsets: 0...4300)
        )
        #expect(!viewport.revealArrivedInPlace())

        #expect(viewport.setPhase(.idle))
        // Once.
        #expect(!viewport.revealArrivedInPlace())
    }

    @Test("a reveal whose album the scroll stands at already arrives at once")
    func revealOfAlbumOnTopArrivesAtOnce() {
        #expect(scrolled().revealScrolls(to: 1000))
    }

    @Test(
        "an album arrives once the row's layout has the scroll at its offset, with the scroll view not reporting it"
    )
    func revealArrivesByTheRowsLayout() {
        let viewport = scrolled()
        #expect(!viewport.revealScrolls(to: 1151))
        let row = PlacedTrackRow(
            trackId: "t1",
            frame: CGRect(x: 0, y: 2300, width: 300, height: 40),
            scroll: AlbumGridScroll(
                offset: 1151,
                visibleHeight: 700,
                offsets: 0...4300
            )
        )

        #expect(viewport.placeRevealedRow(row))

        #expect(viewport.revealedRow(of: "t1", arrived: true) == row)
    }

    @Test("a reveal scrolling to its row measures it wherever it is laid out")
    func rowMeasuredThroughItsScroll() {
        let viewport = scrolled()
        #expect(viewport.revealScrolls(to: 1000))
        let below = placedRow(CGRect(x: 0, y: 1900, width: 300, height: 40))
        #expect(!viewport.placeRevealedRow(below))

        viewport.revealScrollsToRow()
        #expect(viewport.revealedRow(of: "t1", arrived: true) == below)
        // Laid out again, after the visible area grew under the scroll.
        let moved = PlacedTrackRow(
            trackId: "t1",
            frame: CGRect(x: 0, y: 1900, width: 300, height: 40),
            scroll: AlbumGridScroll(
                offset: 1300,
                visibleHeight: 800,
                offsets: 0...4200
            )
        )
        #expect(!viewport.placeRevealedRow(moved))
        #expect(viewport.revealedRow(of: "t1", arrived: true) == moved)
        #expect(moved.scrollOffset == nil, "in full view")
        // Not for another track.
        #expect(viewport.revealedRow(of: "t2", arrived: true) == nil)
    }
}

/// Scrolled 1000 points down 5000 points of content, showing 700.
@MainActor
private func scrolled() -> AlbumGridViewport {
    let viewport = AlbumGridViewport()
    viewport.setScroll(
        AlbumGridScroll(
            offset: 1000,
            visibleHeight: 700,
            offsets: 0...4300
        )
    )
    return viewport
}

/// The row of track t1 at `frame`, measured scrolled 1000
/// points down 5000 points of content, showing 700.
private func placedRow(_ frame: CGRect) -> PlacedTrackRow {
    PlacedTrackRow(
        trackId: "t1",
        frame: frame,
        scroll: AlbumGridScroll(
            offset: 1000,
            visibleHeight: 700,
            offsets: 0...4300
        )
    )
}
