import BaeKit
import FakeCore
import Foundation
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport

/// The fake removes the open album from the grid's reads while its detail is
/// open. The recording shows how the grid closes the detail.
///
/// Spec, §2.1, *How the album grid moves*: when the open album leaves the
/// list, for any reason, its detail closes on the detail's spring and nothing
/// stays selected.
@MainActor
@Suite("An album leaves the list")
struct AlbumLeavesTheListTests {
    @Test(
        "The open album's detail closes on the spring",
        arguments: GridWindowSize.allCases
    )
    func theOpenAlbumsDetailClosesOnTheSpring(
        size: GridWindowSize
    ) async throws {
        try await GridWindow.openFake(
            size,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .delete
            )
        ) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(
                card: title,
                then: .open
            )
            let before = try #require(run.recording.passes().last)
            let albumId = try run.albumId(of: title)
            let albums = try #require(run.handle.albumArea)
            let closed = try await run.closingDetail {
                albums.removeFromList(albumId)
            }
            #expect(run.calls("deleteAlbum").isEmpty)
            let found =
                bridgeAlbumGridDetailShrinks(
                    frames: closed.samples.frames,
                    full: try #require(before.detail).height
                )
                + bridgeAlbumGridScrollInsideContent(
                    frames: closed.samples.frames
                )
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
            #expect(run.target.uiStore.selectedAlbumId == nil)
        }
    }

    @Test("The open album's detail keeps its page while it closes")
    func theOpenAlbumsDetailKeepsItsPage() async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: try GridLibraryFixture.handle(
                albums: GridLibraryFixture.albums,
                change: .delete
            )
        ) { run in
            let title = try #require(run.recording.cardRows().first?.first)
                .title
            _ = try await run.click(card: title, then: .open)
            let track = "\(title) Track 1"
            #expect(try run.lists(track))
            let albumId = try run.albumId(of: title)
            let albums = try #require(run.handle.albumArea)

            albums.removeFromLibrary(albumId)
            try await run.handOnAlbumPageReads(keeping: track)
            try await run.settled("the detail to close") {
                run.showsDetail(of: nil)
            }

            #expect(run.calls("deleteAlbum").isEmpty)
            #expect(run.target.uiStore.selectedAlbumId == nil)
        }
    }

    /// The reads of a grouped grid that say the grid is empty, which answer
    /// apart.
    enum First: String, CaseIterable, CustomTestStringConvertible {
        case sections = "AlbumSectionsSubscription"
        case count = "AlbumsListCountSubscription"

        var testDescription: String {
            switch self {
            case .sections: "the sections first"
            case .count: "the count first"
            }
        }
    }

    @Test(
        "A grouped grid's last album leaves while its detail is open",
        arguments: First.allCases
    )
    func theLastAlbumOfAGroupedGridLeaves(first: First) async throws {
        let page = FakeAlbumPage.album(number: 0, tracks: 4, hasCover: false)
        let handle = FakeAppHandle(
            albumRows: [page.appearance],
            albumPages: [page],
            albumSections: [
                .fixture(
                    "artist-a",
                    title: "Artist A",
                    firstPosition: 0,
                    albumCount: 1
                )
            ],
            albumChange: .list
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle,
            minimumCardRows: 1
        ) { run in
            try await run.groupByArtist()
            _ = try await run.click(
                card: page.appearance.album.title,
                then: .open
            )
            let albums = try #require(run.handle.albumArea)

            albums.changeList(rows: [], sections: [])
            try await run.handOn(read: first.rawValue)
            try await run.settled("every read of the write to answer")

            #expect(try run.lists("No albums"))
            #expect(run.target.uiStore.selectedAlbumId == nil)
        }
    }

    /// Which of a write's reads answers first: core's place of the card on
    /// top, or the grid's rows.
    enum Earlier: String, CaseIterable, CustomTestStringConvertible {
        case place
        case rows

        var reads: [String] {
            switch self {
            case .place: ["AlbumPlaceSubscription"]
            case .rows:
                [
                    "AlbumsListViewSubscription",
                    "AlbumSectionsSubscription",
                    "AlbumsListCountSubscription",
                ]
            }
        }

        var testDescription: String {
            switch self {
            case .place: "the place first"
            case .rows: "the rows first"
            }
        }
    }

    @Test(
        "The album on top leaves with albums above it, and the grid stays at its offset",
        arguments: Earlier.allCases
    )
    func theAlbumOnTopLeavesAndTheOffsetStays(
        earlier: Earlier
    ) async throws {
        // The write takes the album on top and the first artist's only
        // album.
        let rows = (0..<42).map { Self.row($0) }
        let changed = try await writeUnderTheAlbumOnTop(
            rows: [rows[1]] + rows[3...],
            sections: [
                Self.section("b", firstPosition: 0, albumCount: 1),
                Self.section("c", firstPosition: 1, albumCount: 39),
            ],
            earlier: earlier
        )

        #expect(changed.after.content < changed.before.content)
        #expect(abs(changed.after.offset - changed.before.offset) < 0.5)
    }

    @Test(
        "Albums arrive above the album on top, and its card keeps its height on screen",
        arguments: Earlier.allCases
    )
    func albumsArriveAboveTheAlbumOnTop(earlier: Earlier) async throws {
        // The write gives the first artist eight more albums.
        let rows = (0..<42).map { Self.row($0) }
        let arrived = (100..<108).map { Self.row($0) }
        let changed = try await writeUnderTheAlbumOnTop(
            rows: [rows[0]] + arrived + rows[1...],
            sections: [
                Self.section("a", firstPosition: 0, albumCount: 9),
                Self.section("b", firstPosition: 9, albumCount: 1),
                Self.section("c", firstPosition: 10, albumCount: 40),
            ],
            earlier: earlier
        )

        #expect(changed.after.content > changed.before.content)
        try Self.expectTheCardOnTopToStay(changed)
    }

    @Test(
        "More albums than the list has read arrive above the album on top, and its card keeps its height on screen"
    )
    func albumsArriveFarAboveTheAlbumOnTop() async throws {
        // The write puts the album on top past the rows the list reads
        // around the screen.
        let rows = (0..<42).map { Self.row($0) }
        let arrived = (100..<400).map { Self.row($0) }
        let changed = try await writeUnderTheAlbumOnTop(
            rows: [rows[0]] + arrived + rows[1...],
            sections: [
                Self.section("a", firstPosition: 0, albumCount: 301),
                Self.section("b", firstPosition: 301, albumCount: 1),
                Self.section("c", firstPosition: 302, albumCount: 40),
            ],
            earlier: .rows
        )

        #expect(changed.after.content > changed.before.content)
        try Self.expectTheCardOnTopToStay(changed)
    }

    @Test(
        "Albums arrive above the album on top while the heading is partly open, and its card keeps its height on screen"
    )
    func albumsArriveUnderAPartlyOpenHeading() async throws {
        let rows = (0..<42).map { Self.row($0) }
        let arrived = (100..<108).map { Self.row($0) }
        let handle = FakeAppHandle(
            albumRows: rows,
            pagesAlbumGrid: true,
            albumChange: .list
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle,
            minimumCardRows: 1
        ) { run in
            // Less than the scroll that collapses the heading.
            try await run.scroll(by: 40)
            try await run.settled("core to place the card on top")
            let before = try #require(run.recording.passes().last)
            #expect(before.anchor == "album leaving-0")

            let albums = try #require(run.handle.albumArea)
            albums.changeList(rows: arrived + rows, sections: [])
            try await run.settled("every read of the write to answer")

            let after = try #require(run.recording.passes().last)
            #expect(after.anchor == "album leaving-0")
            let was = try #require(Self.height(of: 0, in: before))
            let height = try #require(Self.height(of: 0, in: after))
            #expect(abs(height - was) < 0.5)
        }
    }

    @Test(
        "The album on top moves down its artist's albums, and its card keeps its height on screen",
        arguments: Earlier.allCases
    )
    func theAlbumOnTopMovesDown(earlier: Earlier) async throws {
        // The write leaves every count, so the grid's rows stay where they
        // are.
        let rows = (0..<42).map { Self.row($0) }
        let changed = try await writeUnderTheAlbumOnTop(
            rows: [rows[0], rows[1]] + rows[3...18] + [rows[2]] + rows[19...],
            sections: [
                Self.section("a", firstPosition: 0, albumCount: 1),
                Self.section("b", firstPosition: 1, albumCount: 1),
                Self.section("c", firstPosition: 2, albumCount: 40),
            ],
            earlier: earlier
        )

        #expect(changed.after.offset > changed.before.offset)
        try Self.expectTheCardOnTopToStay(changed)
    }
}

extension AlbumLeavesTheListTests {
    /// Checks that the card of `row(2)` is still on top and stands at the
    /// height on screen it had, after the write and on every pass until
    /// then.
    private static func expectTheCardOnTopToStay(
        _ changed: Written
    ) throws {
        let after = try #require(heightOnTop(in: changed.after))
        let before = try #require(heightOnTop(in: changed.before))
        #expect(changed.after.anchor == onTop)
        #expect(abs(after - before) < 0.5)
        #expect(changed.moved.isEmpty, "moved at offsets \(changed.moved)")
    }

    /// Where the card of `row(2)` stands on screen in `pass`.
    private static func heightOnTop(in pass: MotionRecording.Pass) -> CGFloat? {
        height(of: 2, in: pass)
    }

    /// Where the card of `row(number)` stands on screen in `pass`.
    private static func height(
        of number: Int,
        in pass: MotionRecording.Pass
    ) -> CGFloat? {
        GridMotionChecks.card(ofAlbum: "leaving-\(number)", in: pass)?.frame
            .minY
    }

    /// The grid's last pass before a write and after it, and the offsets of
    /// the passes in between that moved the card on top.
    private struct Written {
        let before: MotionRecording.Pass
        let after: MotionRecording.Pass
        let moved: [Double]
    }

    /// Scrolls a grid of two artists of one album each above an artist of
    /// forty until that artist's first album is on top, then writes `rows`
    /// and `sections`, with `earlier`'s reads answering first. Returns the
    /// grid's last pass before the write and after it.
    private func writeUnderTheAlbumOnTop(
        rows: [BridgeAlbumAppearance],
        sections: [BridgeLibraryBrowseSection],
        earlier: Earlier
    ) async throws -> Written {
        let handle = FakeAppHandle(
            albumRows: (0..<42).map { Self.row($0) },
            albumSections: [
                Self.section("a", firstPosition: 0, albumCount: 1),
                Self.section("b", firstPosition: 1, albumCount: 1),
                Self.section("c", firstPosition: 2, albumCount: 40),
            ],
            pagesAlbumGrid: true,
            albumChange: .list
        )
        var written: Written?
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle,
            minimumCardRows: 1
        ) { run in
            try await run.groupByArtist()
            var steps = 0
            while run.recording.passes().last?.anchor != Self.onTop, steps < 30
            {
                try await run.scroll(by: 100)
                steps += 1
            }
            try await run.settled("core to place the card on top")
            let before = try #require(run.recording.passes().last)
            #expect(before.anchor == Self.onTop)

            let albums = try #require(run.handle.albumArea)
            albums.changeList(rows: rows, sections: sections)
            for read in earlier.reads {
                try await run.handOn(read: read)
            }
            try await run.settled("every read of the write to answer")

            // Until every read of the write has answered, no frame shows the
            // rows of one state of the library at the other's scroll.
            let was = try #require(Self.heightOnTop(in: before))
            let moved = run.recording.passes()
                .filter { $0.time > before.time }
                .filter { pass in
                    Self.heightOnTop(in: pass).map { abs($0 - was) >= 0.5 }
                        ?? false
                }
                .map(\.offset)
            written = Written(
                before: before,
                after: try #require(run.recording.passes().last),
                moved: moved
            )
        }
        return try #require(written)
    }

    /// What the grid's recording calls the card of the artist of forty's
    /// first album, `row(2)`, on top.
    private static let onTop = "album leaving-2"

    private static func row(_ number: Int) -> BridgeAlbumAppearance {
        BridgeAlbumAppearance(
            album: makeBridgeAlbum(
                id: "leaving-\(number)",
                title: "Album Title \(number)",
                artistNames: "Artist Name",
                primaryReleaseId: "release-\(number)"
            ),
            primaryReleaseUnplayable: false,
            displayArtistLine: nil
        )
    }

    private static func section(
        _ artist: String,
        firstPosition: UInt64,
        albumCount: UInt64
    ) -> BridgeLibraryBrowseSection {
        .fixture(
            "artist-\(artist)",
            title: "Artist \(artist.uppercased())",
            firstPosition: firstPosition,
            albumCount: albumCount
        )
    }
}
