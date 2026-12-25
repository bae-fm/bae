import AppKit
import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the grid keeps on top at a width whose content ends before the scroll
/// reaches the slot it kept, as an open album closes there.
///
/// Spec, §2.1, *How the album grid moves*: "When the width then changes again,
/// the grid goes back to that album, where the list has it now, unless the
/// person has scrolled, opened or closed an album, picked another order,
/// turned grouping by artist on or off, or gone to another list since."
@MainActor
@Suite("The grid stopped short with an album open", .serialized)
struct AlbumGridStoppedShortWindowTests {
    /// A window of three columns, so low that the end of the list leaves the
    /// row before the last on top, partly scrolled past.
    private static let home = NSSize(width: 900, height: 600)
    /// A window of five columns, where that row's cards are in the last row,
    /// so that the end of the list stops the grid short of them.
    private static let stopping = NSSize(width: 1_400, height: 600)
    /// As `stopping`, and high enough to show the detail above the last row.
    private static let stoppingHigh = NSSize(width: 1_400, height: 900)

    @Test("closing an album gives no place back")
    func closingAnAlbumGivesNoPlaceBack() async throws {
        try await Self.open { run in
            try await Self.resize(run, to: Self.home)
            try await run.scroll(to: .end)
            let onTop = try Self.cardOnTop(run)
            // An album of the row above opens, and the grid returns to its
            // end, with the same card on top under the detail.
            try await run.scroll(by: -520)
            let above = try #require(
                run.recording.cardRows().first?.first?.title
            )
            _ = try await run.click(card: above, then: .open)
            try await run.scroll(to: .end)
            #expect(try Self.cardOnTop(run) == onTop)
            let left = try Self.screenTop(of: onTop, in: run)

            try await Self.resize(run, to: Self.stoppingHigh)
            try #require(
                abs(try Self.screenTop(of: onTop, in: run) - left) > 1,
                "the wider window reached the card on top"
            )
            let close = try run.middle(of: "Close")
            let (_, over) = try await run.change(
                counting: .closeAlbumDetailByButton,
                settling: "the detail to close",
                until: { run.showsDetail(of: nil) }
            ) {
                try run.click(at: close)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            let nowOnTop = try Self.cardOnTop(run)
            let stood = try Self.screenTop(of: nowOnTop, in: run)

            // The first width comes back with the card now on top where it
            // stands, with no way back to the card that was on top there.
            try await Self.resize(run, to: Self.home)
            #expect(
                abs(try Self.screenTop(of: nowOnTop, in: run) - stood) < 0.5
            )
        }
    }

    @Test("the open album leaving keeps the way back")
    func theOpenAlbumLeavingKeepsTheWayBack() async throws {
        try await Self.open { run in
            try await Self.resize(run, to: Self.home)
            // The first album of the list opens, far above where the person
            // scrolls to.
            let first = try #require(
                run.recording.cardRows().first?.first?.title
            )
            _ = try await run.click(card: first, then: .open)
            try await run.scroll(to: .end)
            let onTop = try Self.cardOnTop(run)
            let left = try Self.screenTop(of: onTop, in: run)

            try await Self.resize(run, to: Self.stopping)
            try #require(
                abs(try Self.screenTop(of: onTop, in: run) - left) > 1,
                "the wider window reached the card on top"
            )
            let albumId = try run.albumId(of: first)
            let albums = try #require(run.handle.albumArea)
            _ = try await run.closingDetail {
                albums.removeFromList(albumId)
            }

            try await Self.resize(run, to: Self.home)
            #expect(abs(try Self.screenTop(of: onTop, in: run) - left) < 0.5)
        }
    }

    /// The Library over the fixture's albums, where an album can leave the
    /// list.
    private static func open(
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .delete
            )
        ) { run in
            try await body(run)
        }
    }

    /// Gives the window `size`, with its top left corner where it was.
    private static func resize(_ run: GridWindow, to size: NSSize)
        async throws
    {
        let frame = run.window.frame
        _ = try await run.change(settling: "the grid in \(size)") {
            run.window.setFrame(
                CGRect(
                    x: frame.minX,
                    y: frame.maxY - size.height,
                    width: size.width,
                    height: size.height
                ),
                display: true
            )
        }
    }

    /// The title of the leftmost card of the row on top.
    private static func cardOnTop(_ run: GridWindow) throws -> String {
        let pass = try #require(run.recording.passes().last)
        let top = try #require(GridMotionChecks.topCard(pass))
        let albumId = try #require(pass.albums[top.key])
        return try #require(
            run.recording.albumIds().first { $0.value == albumId }?.key
        )
    }

    /// How far below the top of the grid's visible area the card titled
    /// `title` stands.
    private static func screenTop(of title: String, in run: GridWindow) throws
        -> CGFloat
    {
        let pass = try #require(run.recording.passes().last)
        let key = try #require(
            run.recording.key(of: title, in: pass),
            "the pass has no slot for \(title)"
        )
        return try #require(pass.slots[key]).minY - pass.visible.minY
    }
}
