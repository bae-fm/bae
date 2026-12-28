import BaeKit
import FakeCore
import Foundation
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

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
                    full: try #require(before.detail).height,
                    shares: try closed.springShares
                )
                + bridgeMotionScrollInsideContent(
                    frames: closed.samples.frames.map(\.view)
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
        "Albums arrive at an earlier artist while the album on top is far into its artist's albums, and its card keeps its height on screen"
    )
    func albumsArriveFarBeforeTheArtistOnTop() async throws {
        // The rows around the screen are all of the last artist, so they say
        // nothing of the artists before it. The write gives the first artist
        // seven more albums, which no grid of two to six columns fills whole
        // rows with, so the old rows under the new groups put the card in
        // another column.
        let rows = (0..<102).map { Self.row($0) }
        let arrived = (300..<307).map { Self.row($0) }
        let changed = try await writeUnderTheAlbumOnTop(
            rows: [rows[0]] + arrived + rows[1...],
            sections: [
                Self.section("a", firstPosition: 0, albumCount: 8),
                Self.section("b", firstPosition: 8, albumCount: 1),
                Self.section("c", firstPosition: 9, albumCount: 100),
            ],
            earlier: .sections,
            lastArtistAlbums: 100,
            scrollingPast: 50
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
    @Test(
        "An album that two artists share keeps both cards while a read of the list has failed"
    )
    func aSharedAlbumKeepsBothCardsAfterAFailedRead() async throws {
        try await Self.withASharedAlbum { run in
            var steps = 0
            while Self.sharedCards(in: run).count < 2, steps < 30 {
                try await run.scroll(by: 100)
                steps += 1
            }
            try await run.settled("core to place the card on top")
            try #require(Self.sharedCards(in: run).count == 2)

            try await Self.addAnAlbumAfterAFailedRead(run)

            let cards = Self.sharedCards(in: run)
            #expect(
                cards.keys.sorted() == [
                    "album(\"\(Self.shared.album.id)\", "
                        + #"sectionId: Optional("artist-1"))"#,
                    "album(\"\(Self.shared.album.id)\", "
                        + #"sectionId: Optional("artist-2"))"#,
                ]
            )
            let origins = cards.values.map(\.origin)
            #expect(Set(origins.map { "\($0)" }).count == 2)
        }
    }

    @Test(
        "A shared album's detail stays with the card it was opened from while a read of the list has failed"
    )
    func aSharedAlbumsDetailKeepsItsCardAfterAFailedRead() async throws {
        try await Self.withASharedAlbum { run in
            let title = Self.shared.album.title
            var steps = 0
            while run.recording.card(title) == nil, steps < 30 {
                try await run.scroll(by: 100)
                steps += 1
            }
            // The first of the two cards on screen is artist-1's.
            try await run.clickAndSettle(card: title, then: .open)

            try await Self.addAnAlbumAfterAFailedRead(run)

            // The added album moved the card down a row.
            try await run.scroll(by: 300)
            try await run.clickAndSettle(card: title, then: .closed)
        }
    }

    /// The page of the album that both artists share.
    private static var shared: FakeAlbumPage {
        FakeAlbumPage.album(number: 7, tracks: 4, hasCover: false)
    }

    /// A grid grouped by artist where artist-1 has albums 1 to 6 and the
    /// shared album, and artist-2 the shared album and albums 8 to 20.
    private static func withASharedAlbum(
        _ body: (GridWindow) async throws -> Void
    ) async throws {
        let handle = FakeAppHandle(
            albumRows: firstArtistsRows + secondArtistsRows,
            albumPages: [shared],
            albumSections: [
                section("1", firstPosition: 0, albumCount: 7),
                section("2", firstPosition: 7, albumCount: 14),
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
            try await body(run)
        }
    }

    private static var firstArtistsRows: [BridgeAlbumAppearance] {
        (1...6).map { row($0) } + [shared.appearance]
    }

    private static var secondArtistsRows: [BridgeAlbumAppearance] {
        [shared.appearance] + (8...20).map { row($0) }
    }

    /// Fails the list's count, adds an album at the start of artist-1, and
    /// hands on the list's window alone.
    private static func addAnAlbumAfterAFailedRead(
        _ run: GridWindow
    ) async throws {
        let albums = try #require(run.handle.albumArea)
        albums.failListCounts(
            BridgeError.Diagnostic(category: .database, detail: "locked")
        )
        try await run.handOn(read: "AlbumsListCountSubscription")
        albums.changeList(
            rows: [row(100)] + firstArtistsRows + secondArtistsRows,
            sections: [
                section("1", firstPosition: 0, albumCount: 8),
                section("2", firstPosition: 8, albumCount: 14),
            ]
        )
        try await run.handOn(read: "AlbumsListViewSubscription")
    }
}

extension AlbumLeavesTheListTests {
    @Test(
        "A grouped grid keeps its rows until they answer as its groups do"
    )
    func aGroupedGridKeepsItsRowsUntilTheyAnswerAsItsGroupsDo() async throws {
        let rows = (0..<4).map { Self.row($0) }
        let handle = FakeAppHandle(
            albumRows: rows,
            albumSections: [
                Self.section("a", firstPosition: 0, albumCount: 2),
                Self.section("b", firstPosition: 2, albumCount: 2),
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
            let line = try #require(run.fake).line
            let card = { (number: Int, artist: String) in
                Self.card(of: number, under: artist, in: run)
            }
            let stays = try #require(card(1, "a"))

            // The first artist's first album leaves, and the artists' groups
            // answer before the list's rows.
            line.hold(read: "AlbumsListViewSubscription")
            let drawnCards = run.recorder.count(of: .cardContent)
            let over = try await run.overBudget(
                .libraryGrid(.groupedAlbumLeaves),
                performing: {
                    try #require(run.handle.albumArea)
                        .changeList(
                            rows: Array(rows.dropFirst()),
                            sections: [
                                Self.section(
                                    "a",
                                    firstPosition: 0,
                                    albumCount: 1
                                ),
                                Self.section(
                                    "b",
                                    firstPosition: 1,
                                    albumCount: 2
                                ),
                            ]
                        )
                    try await run.settled("the groups to answer")

                    // The old rows under the new groups would put the second
                    // album under the second artist.
                    #expect(card(1, "b") == nil)
                    #expect(card(1, "a") == stays)
                    #expect(
                        run.recorder.count(of: .cardContent) == drawnCards
                    )

                    while line.handOn(read: "AlbumsListViewSubscription") {
                        try await run.settled("the grid to take the rows")
                    }
                }
            )

            #expect(card(0, "a") == nil)
            #expect(card(1, "a") != nil)
            #expect(card(1, "b") == nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Albums that arrive while the grid is at its top show first")
    func albumsArrivingAtTheTopShowFirst() async throws {
        let albums = (0..<30)
            .map { number in
                FakeAlbumPage.album(number: number, tracks: 4, hasCover: false)
            }
        let open = albums[0].album
        let handle = FakeAppHandle(
            albumRows: albums.map(\.appearance),
            albumPages: albums,
            albumChange: .list
        )
        try await GridWindow.openFake(
            .landscape,
            hosting: .library,
            handle: handle
        ) { run in
            try await run.clickAndSettle(card: open.title, then: .open)
            let pass = try #require(run.recording.passes().last)
            // A whole row of albums, which puts the open one a row down.
            let arrived = GridMotionChecks.topRow(pass).indices
                .map { index in
                    FakeAlbumPage.album(
                        number: 100 + index,
                        tracks: 4,
                        hasCover: false
                    )
                }
            let first = try #require(arrived.first).album.id
            let card = { (albumId: String) in
                run.recording.passes().last
                    .flatMap {
                        GridMotionChecks.card(ofAlbum: albumId, in: $0)?.frame
                    }
            }
            let top = try #require(card(open.id))

            let over = try await run.overBudget(
                .libraryGrid(.albumsArriveAtTheTop),
                settling: "the grid to show the new albums",
                until: { card(first) != nil }
            ) {
                try #require(run.handle.albumArea)
                    .changeList(rows: (arrived + albums).map(\.appearance))
            }

            #expect(run.recording.passes().last?.offset == 0)
            #expect(card(first)?.origin == top.origin)
            #expect(try #require(card(open.id)).minY > top.minY)
            #expect(run.showsDetail(of: open.id))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension AlbumLeavesTheListTests {
    /// Which of a write's reads answers first: core's place of the card on
    /// top, the grid's rows, or the artists' groups.
    enum Earlier: String, CaseIterable, CustomTestStringConvertible {
        case place
        case rows
        case sections

        var reads: [String] {
            switch self {
            case .place: ["AlbumPlaceSubscription"]
            case .rows:
                [
                    "AlbumsListViewSubscription",
                    "AlbumSectionsSubscription",
                    "AlbumsListCountSubscription",
                ]
            case .sections:
                [
                    "AlbumSectionsSubscription",
                    "AlbumsListCountSubscription",
                    "AlbumsListViewSubscription",
                ]
            }
        }

        var testDescription: String {
            switch self {
            case .place: "the place first"
            case .rows: "the rows first"
            case .sections: "the sections first"
            }
        }
    }

    /// Checks that the card on top before the write is still on top and
    /// stands at the height on screen it had, after the write and on every
    /// pass until then.
    private static func expectTheCardOnTopToStay(
        _ changed: Written
    ) throws {
        let after = try #require(
            height(of: changed.onTop, in: changed.after)
        )
        let before = try #require(
            height(of: changed.onTop, in: changed.before)
        )
        #expect(changed.after.anchor == changed.before.anchor)
        #expect(abs(after - before) < 0.5)
        #expect(changed.moved.isEmpty, "moved at offsets \(changed.moved)")
    }

    /// The frames of the shared album's cards wholly on screen in the grid's
    /// last pass, by slot name.
    private static func sharedCards(in run: GridWindow) -> [String: CGRect] {
        guard let pass = run.recording.passes().last else { return [:] }
        return pass.slots.filter {
            pass.albums[$0.key] == shared.album.id
                && pass.visible.contains($0.value)
        }
    }

    /// The frame of the card of `row(number)` under `artist` in the grid's
    /// last pass.
    private static func card(
        of number: Int,
        under artist: String,
        in run: GridWindow
    ) -> CGRect? {
        run.recording.passes().last?
            .slots[
                "album(\"leaving-\(number)\", "
                    + "sectionId: Optional(\"artist-\(artist)\"))"
            ]
    }

    /// Where the card of `row(number)` stands on screen in `pass`.
    private static func height(
        of number: Int,
        in pass: MotionRecording.Pass
    ) -> CGFloat? {
        frame(of: number, in: pass)?.minY
    }

    /// The frame of the card of `row(number)` on screen in `pass`.
    private static func frame(
        of number: Int,
        in pass: MotionRecording.Pass
    ) -> CGRect? {
        GridMotionChecks.card(ofAlbum: "leaving-\(number)", in: pass)?.frame
    }

    /// The number of the row whose card was on top before a write, the grid's
    /// last pass before the write and after it, and the offsets of the passes
    /// in between that showed that card where neither of those passes does.
    private struct Written {
        let onTop: Int
        let before: MotionRecording.Pass
        let after: MotionRecording.Pass
        let moved: [Double]
    }

    /// Scrolls a grid of two artists of one album each above an artist of
    /// `lastArtistAlbums` until that artist's first album is on top, or, given
    /// `scrollingPast`, until a row of that number or a later one is, then
    /// writes `rows` and `sections`, with `earlier`'s reads answering first.
    /// Returns the grid's last pass before the write and after it.
    private func writeUnderTheAlbumOnTop(
        rows: [BridgeAlbumAppearance],
        sections: [BridgeLibraryBrowseSection],
        earlier: Earlier,
        lastArtistAlbums: Int = 40,
        scrollingPast: Int? = nil
    ) async throws -> Written {
        let handle = FakeAppHandle(
            albumRows: (0..<(lastArtistAlbums + 2)).map { Self.row($0) },
            albumSections: [
                Self.section("a", firstPosition: 0, albumCount: 1),
                Self.section("b", firstPosition: 1, albumCount: 1),
                Self.section(
                    "c",
                    firstPosition: 2,
                    albumCount: UInt64(lastArtistAlbums)
                ),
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
            let reached = {
                let top = Self.numberOnTop(in: run.recording.passes().last)
                guard let scrollingPast else { return top == 2 }
                return top.map { $0 >= scrollingPast } ?? false
            }
            while !reached(), steps < 30 {
                try await run.scroll(by: scrollingPast == nil ? 100 : 1000)
                steps += 1
            }
            try await run.settled("core to place the card on top")
            let before = try #require(run.recording.passes().last)
            #expect(reached())
            let onTop = try #require(Self.numberOnTop(in: before))

            let albums = try #require(run.handle.albumArea)
            albums.changeList(rows: rows, sections: sections)
            for read in earlier.reads {
                try await run.handOn(read: read)
            }
            try await run.settled("every read of the write to answer")

            let after = try #require(run.recording.passes().last)
            let moved = Self.moves(
                of: onTop,
                before: before,
                after: after,
                in: run.recording.passes()
            )
            written = Written(
                onTop: onTop,
                before: before,
                after: after,
                moved: moved
            )
        }
        return try #require(written)
    }

    /// The offsets of the passes after `before` that show the card of
    /// `row(number)` where neither `before` nor `after` does. Until every
    /// read of a write has answered, no frame shows the rows of one state of
    /// the library at the other's scroll or under the other's groups.
    private static func moves(
        of number: Int,
        before: MotionRecording.Pass,
        after: MotionRecording.Pass,
        in passes: [MotionRecording.Pass]
    ) -> [Double] {
        let ends = [before, after].compactMap { frame(of: number, in: $0) }
        return
            passes
            .filter { $0.time > before.time }
            .filter { pass in
                frame(of: number, in: pass)
                    .map { frame in
                        !ends.contains {
                            abs(frame.minX - $0.minX) < 0.5
                                && abs(frame.minY - $0.minY) < 0.5
                        }
                    }
                    ?? false
            }
            .map(\.offset)
    }

    /// The number of the row whose card `pass` has on top.
    private static func numberOnTop(in pass: MotionRecording.Pass?) -> Int? {
        pass?.anchor.split(separator: "-").last.flatMap { Int($0) }
    }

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
