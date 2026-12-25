import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import AlbumGrid
@testable import MacComponents
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// The album grid and the library's heading in a window that reads from right
/// to left.
@MainActor
@Suite("The album grid from right to left")
struct AlbumGridDirectionTests {
    /// The albums' titles in the order the grid lists them.
    private static let titles = GridLibraryFixture.albums.map(\.album.title)

    private static func open(
        pictures: Bool = false,
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            layoutDirection: .rightToLeft,
            pictures: pictures,
            body
        )
    }

    @Test("The first card is at the right of its row")
    func theFirstCardIsAtTheRight() async throws {
        try await Self.open { run in
            let rows = run.recording.cardRows()
            let first = try #require(rows.first)
            let second = try #require(rows.dropFirst().first)
            #expect(
                first.map(\.title)
                    == Self.titles.prefix(first.count).reversed()
            )
            #expect(
                second.map(\.title)
                    == Self.titles.dropFirst(first.count).prefix(second.count)
                    .reversed()
            )
        }
    }

    @Test("A card's title, artist line and year start at the right")
    func aCardsWordsStartAtTheRight() async throws {
        try await Self.open(pictures: true) { run in
            try await run.waitForCovers()
            let card = try #require(run.recording.cardRows().first?.last)
            let pixels = try #require(run.recording.frames().last).pixels()
            let layout = AlbumCardLayout(
                width: card.frame.width,
                showsArtistLine: true
            )
            let cover = layout.cover.offsetBy(
                dx: card.frame.minX,
                dy: card.frame.minY
            )
            let lines = try [
                layout.title, #require(layout.artistLine), layout.year,
            ]
            let words = try lines.map { line in
                try #require(
                    Self.drawnSpan(
                        in: line.offsetBy(
                            dx: card.frame.minX,
                            dy: card.frame.minY
                        ),
                        across: card.frame,
                        of: pixels
                    ),
                    "no words are drawn in \(line) of \(card.title)"
                )
            }
            for span in words {
                #expect(
                    abs(CGFloat(span.upperBound) - cover.maxX) <= 3,
                    "the words span \(span), the cover \(cover)"
                )
            }
            // The title can fill the column; the artist and the year are
            // short.
            for span in words.dropFirst() {
                #expect(
                    CGFloat(span.lowerBound) > cover.midX,
                    "the words span \(span), the cover \(cover)"
                )
            }
        }
    }

    /// The columns of `card` in which the rows of `line` draw something over
    /// the page, which the card's padding shows.
    private static func drawnSpan(
        in line: CGRect,
        across card: CGRect,
        of pixels: MotionRecording.Pixels
    ) -> ClosedRange<Int>? {
        let page = pixels.colour(x: Int(card.minX) + 1, y: Int(line.midY))
        let drawn = (Int(card.minX) + 1..<Int(card.maxX) - 1)
            .filter { x in
                (Int(line.minY)..<Int(line.maxY))
                    .contains { y in
                        !MotionRecording.Pixels.similar(
                            pixels.colour(x: x, y: y),
                            page
                        )
                    }
            }
        guard let first = drawn.first, let last = drawn.last else { return nil }
        return first...last
    }

    @Test("The options button is at the cover's left")
    func theOptionsButtonIsAtTheCoversLeft() async throws {
        try await Self.open { run in
            let card = try #require(run.recording.cardRows().first?.last)
            let content = try #require(run.window.contentView)
            let document = try #require(
                content.firstDescendant(ofType: AlbumGridDocumentView.self)
            )
            let tile = try #require(
                SnapshotTestSupport.descendants(of: content)
                    .compactMap { $0 as? MacAlbumTile }
                    .first { $0.props.title == card.title }
            )
            let pointer = try #require(
                NSEvent.mouseEvent(
                    with: .mouseMoved,
                    location: run.inWindow(
                        CGPoint(x: card.frame.midX, y: card.frame.midY)
                    ),
                    modifierFlags: [],
                    timestamp: ProcessInfo.processInfo.systemUptime,
                    windowNumber: run.window.windowNumber,
                    context: nil,
                    eventNumber: 0,
                    clickCount: 0,
                    pressure: 0
                )
            )
            document.mouseMoved(with: pointer)
            try await run.settled("the card to show its options button") {
                tile.optionsButton?.superview === tile
            }
            let button = try #require(tile.optionsButton)
            let shown = MotionRecorder.fromTop(
                button.convert(button.bounds, to: nil),
                in: run.window
            )
            let cover = AlbumCardLayout(
                width: card.frame.width,
                showsArtistLine: true
            )
            .cover.offsetBy(dx: card.frame.minX, dy: card.frame.minY)
            #expect(
                abs(shown.minX - cover.minX - ThemeSpace.compact) <= 1,
                "the button is at \(shown), the cover at \(cover)"
            )
        }
    }

    @Test("A scroller that takes space is at the left")
    func aScrollerThatTakesSpaceIsAtTheLeft() async throws {
        try await Self.open { run in
            let scroll = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: AlbumGridNSScrollView.self)
            )
            // The Mac's own setting picks the style: a legacy scroller takes
            // width beside the cards.
            scroll.scrollerStyle = .legacy
            scroll.tile()
            let scroller = try #require(scroll.verticalScroller)
            #expect(scroller.frame.minX == 0)
            #expect(scroll.contentView.frame.minX == scroller.frame.width)
            #expect(scroll.contentView.frame.maxX == scroll.bounds.width)
        }
    }

    @Test("A click opens the card under it, after a scroll")
    func aClickSelectsTheCardUnderIt() async throws {
        try await Self.open { run in
            try await run.scroll(to: .middle)
            let row = try #require(run.recording.cardRows().first)
            let rightmost = try #require(row.last)
            let places = try row.map { card in
                try #require(Self.titles.firstIndex(of: card.title))
            }
            #expect(Self.titles.firstIndex(of: rightmost.title) == places.min())
            _ = try await run.click(card: rightmost.title, then: .open)
        }
    }

    @Test(
        "A long Hebrew card title keeps its start, its ellipsis at the left",
        arguments: [LayoutDirection.leftToRight, .rightToLeft]
    )
    func aLongHebrewCardTitleIsCutAtItsEnd(
        direction: LayoutDirection
    ) throws {
        let cutAtItsEnd = try AlbumCardTitleDrawing.draws(
            "אבג דהו זחט",
            asCutTo: "אבג דהו…",
            direction: direction
        )
        #expect(cutAtItsEnd)
    }

    @Test("VoiceOver reads each row from the right")
    func voiceOverReadsEachRowFromTheRight() async throws {
        try await Self.open { run in
            let shown = run.recording.cardRows().prefix(2)
                .reduce(0) { $0 + $1.count }
            let titles = Set(Self.titles)
            let read =
                try AccessibilityTree.read(
                    of: run.window,
                    subject: "the grid's window"
                )
                .nodes.compactMap(\.textWords).filter(titles.contains)
            #expect(
                Array(read.prefix(shown)) == Array(Self.titles.prefix(shown))
            )
        }
    }

    @Test("The heading's name is at the right, its controls at the left")
    func theHeadingsNameIsAtTheRight() async throws {
        try await Self.open { run in
            let row = try #require(run.recording.cardRows().first)
            let left = try #require(row.first).frame
            let right = try #require(row.last).frame
            let heading = try #require(
                run.window.contentView?
                    .firstDescendant(ofType: MacLibraryHeading.self)
            )
            // The heading's row holds Back, the name and the controls.
            let parts = try #require(heading.subviews.first).subviews
            try #require(parts.count == 3)
            @MainActor
            func shown(_ view: NSView) -> CGRect {
                MotionRecorder.fromTop(
                    view.convert(view.bounds, to: nil),
                    in: run.window
                )
            }
            let name = shown(parts[1])
            let controls = shown(parts[2])
            let padding = AlbumCardLayout.padding
            #expect(
                abs(name.maxX - (right.maxX - padding)) <= 2,
                "the name is at \(name), the first column at \(right)"
            )
            #expect(
                abs(controls.minX - (left.minX + padding)) <= 2,
                "the controls are at \(controls), the last column at \(left)"
            )
        }
    }

    @Test("A detail opens under its row, in line with the first column")
    func aDetailOpensUnderItsRow() async throws {
        try await Self.open { run in
            let first = try #require(run.recording.cardRows().first?.last)
            #expect(first.title == Self.titles[0])
            _ = try await run.click(card: Self.titles[0], then: .open)
            let pass = try #require(run.recording.passes().last)
            let detail = try #require(pass.detail)
            let card = try run.slot(of: Self.titles[0], in: pass)
            #expect(
                abs(detail.maxX - card.maxX) <= 1,
                "the detail is at \(detail), the first column's card at \(card)"
            )
            #expect(detail.minY >= card.maxY)
        }
    }
}
