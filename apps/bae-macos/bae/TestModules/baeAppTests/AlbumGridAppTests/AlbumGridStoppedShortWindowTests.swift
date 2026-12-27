import AppKit
import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the grid keeps on top as an open album closes or leaves the list, and
/// through the change of the columns' width that follows.
///
/// Spec, §2.1, *How the album grid moves*: "When the width then changes again,
/// the grid goes back to that album, where the list has it now, unless the
/// person has scrolled, opened or closed an album, picked another order,
/// turned grouping by artist on or off, or gone to another list since."
@MainActor
@Suite("What the grid keeps on top as an open album goes", .serialized)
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
            _ = try await Self.stopShortUnderAnOpenAlbum(run)
            let close = try run.middle(of: "Close")
            let (_, over) = try await run.change(
                counting: .albumDetail(.closeAlbumDetailByButton),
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

    @Test("an open album its page finds gone first keeps the way back")
    func anAlbumThePageFindsGoneKeepsTheWayBack() async throws {
        try await Self.open { run in
            let short = try await Self.stopShortUnderAnOpenAlbum(run)
            let above = short.opened
            let albumId = try run.albumId(of: above)
            let albums = try #require(run.handle.albumArea)
            let line = try #require(run.fake).line
            // The open album is deleted on another device, and its page
            // answers for that before core says where the cards stand.
            let places = "AlbumPlaceSubscription"
            line.hold(read: places)
            albums.removeFromLibrary(albumId)
            try await run.handOnAlbumPageReads(keeping: "\(above) Track 1")
            try #require(run.showsDetail(of: nil), "\(run.detailState())")
            // Core says where the card that the grid stopped short of
            // stands now.
            try await run.handOn(read: places)
            _ = try await run.change(
                settling: "the deleted album to leave the grid",
                until: { run.recording.card(above) == nil }
            ) {}

            try await Self.resize(run, to: Self.home)
            let stands = try Self.screenTop(of: short.onTop, in: run)
            #expect(abs(stands - short.left) < 0.5)
        }
    }

    @Test("deleting the open album's only release keeps the way back")
    func deletingTheOpenAlbumsOnlyReleaseKeepsTheWayBack() async throws {
        try await Self.keepsTheWayBack(
            deleting: "Delete release",
            call: "deleteRelease"
        )
    }

    @Test("deleting the open album keeps the way back")
    func deletingTheOpenAlbumKeepsTheWayBack() async throws {
        try await Self.keepsTheWayBack(
            deleting: "Delete album…",
            call: "deleteAlbum"
        )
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

    @Test("an album leaving with its detail on top keeps the row on top")
    func anAlbumLeavingWithItsDetailOnTopKeepsTheRowOnTop() async throws {
        try await Self.open { run in
            try await Self.resize(run, to: Self.home)
            let first = try #require(
                run.recording.cardRows().first?.first?.title
            )
            _ = try await run.click(card: first, then: .open)
            try await run.scroll(by: 500)
            let pass = try #require(run.recording.passes().last)
            try #require(pass.anchor == "detail", "on top: \(pass.anchor)")
            let albumId = try run.albumId(of: first)
            let albums = try #require(run.handle.albumArea)
            _ = try await run.closingDetail {
                albums.removeFromList(albumId)
            }
            let onTop = try Self.cardOnTop(run)
            let stood = try Self.screenTop(of: onTop, in: run)

            // The grid keeps what shows now on top through a new column
            // count.
            try await Self.resize(run, to: Self.stopping)
            #expect(abs(try Self.screenTop(of: onTop, in: run) - stood) < 0.5)
        }
    }

    /// Where a window stopped short with an album open.
    private struct StoppedShort {
        /// The open album's title.
        let opened: String
        /// The card that was on top before the window widened.
        let onTop: String
        /// How far below the top of the grid that card stood.
        let left: CGFloat
    }

    /// The person deletes the open album of a grid stopped short, through
    /// `item` of its page's menu, and core answers the delete, which calls
    /// `call`, before it says where the cards stand.
    private static func keepsTheWayBack(
        deleting item: String,
        call: String
    ) async throws {
        try await open { run in
            let short = try await stopShortUnderAnOpenAlbum(run)
            let line = try #require(run.fake).line
            let places = "AlbumPlaceSubscription"
            line.hold(read: places)
            let options = try run.pageControl("Album options")
            try await run.withKeyFocus {
                try await run.deleteFromPage(item, options: options)
                try await run.settled("the delete to make its change")
            }
            try #require(line.handOnWritten(call: call))
            // The grid draws the close once core says where the cards
            // stand.
            try await run.settled("the page to close") {
                run.target.uiStore.selectedAlbumId == nil
            }
            try await run.handOn(read: places)
            _ = try await run.change(
                settling: "the deleted album to leave the grid",
                until: { run.recording.card(short.opened) == nil }
            ) {}

            try await resize(run, to: home)
            let stands = try screenTop(of: short.onTop, in: run)
            #expect(abs(stands - short.left) < 0.5)
        }
    }

    /// Opens an album of the row above the end of the list in the home
    /// window, returns to the end, and widens the window until the end stops
    /// the grid short of the card on top.
    private static func stopShortUnderAnOpenAlbum(
        _ run: GridWindow
    ) async throws -> StoppedShort {
        try await resize(run, to: home)
        try await run.scroll(to: .end)
        let onTop = try cardOnTop(run)
        // The grid returns to its end with the same card on top, under the
        // detail.
        try await run.scroll(by: -520)
        let above = try #require(run.recording.cardRows().first?.first?.title)
        _ = try await run.click(card: above, then: .open)
        try await run.scroll(to: .end)
        #expect(try cardOnTop(run) == onTop)
        let left = try screenTop(of: onTop, in: run)

        try await resize(run, to: stoppingHigh)
        try #require(
            abs(try screenTop(of: onTop, in: run) - left) > 1,
            "the wider window reached the card on top"
        )
        return StoppedShort(opened: above, onTop: onTop, left: left)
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
        return try run.slot(of: title, in: pass).minY - pass.visible.minY
    }
}
