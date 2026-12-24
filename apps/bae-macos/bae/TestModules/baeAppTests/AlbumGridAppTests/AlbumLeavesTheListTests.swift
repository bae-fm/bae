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
                GridMotionChecks.shrinks(closed.samples, before: before)
                + GridMotionChecks.scroll(closed.samples)
            #expect(
                found.isEmpty,
                "\(found.prefix(4).joined(separator: " / "))"
            )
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
        "The album on top leaves with albums above it, and the grid stays at its offset"
    )
    func theAlbumOnTopLeavesAndTheOffsetStays() async throws {
        // Two artists of one album each above an artist of forty, whose first
        // album goes on top.
        let rows = (0..<42).map { Self.row($0) }
        let handle = FakeAppHandle(
            albumRows: rows,
            albumSections: [
                Self.section("a", firstPosition: 0, albumCount: 1),
                Self.section("b", firstPosition: 1, albumCount: 1),
                Self.section("c", firstPosition: 2, albumCount: 40),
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
            var steps = 0
            while run.recording.passes().last?.anchor != Self.onTop, steps < 30
            {
                try await run.scroll(by: 100)
                steps += 1
            }
            try await run.settled("core to place the card on top")
            let before = try #require(run.recording.passes().last)
            #expect(before.anchor == Self.onTop)

            // The write takes the album on top and the first artist's only
            // album. Core's place of the card answers before the rows do.
            let albums = try #require(run.handle.albumArea)
            albums.changeList(
                rows: [rows[1]] + rows[3...],
                sections: [
                    Self.section("b", firstPosition: 0, albumCount: 1),
                    Self.section("c", firstPosition: 1, albumCount: 39),
                ]
            )
            try await run.handOn(read: "AlbumPlaceSubscription")
            try await run.settled("every read of the write to answer")

            let after = try #require(run.recording.passes().last)
            #expect(after.content < before.content)
            #expect(abs(after.offset - before.offset) < 0.5)
        }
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
