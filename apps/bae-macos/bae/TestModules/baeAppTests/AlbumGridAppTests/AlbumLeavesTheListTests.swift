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
}
