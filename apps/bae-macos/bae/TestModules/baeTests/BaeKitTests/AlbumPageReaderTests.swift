import BaeKit
import BaeKitStore
import Testing

@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeTestSupport

@Suite("AlbumPageReader")
struct AlbumPageReaderTests {
    @MainActor
    @Test(
        "answers for the release shown before change nothing, and Retry after a failed read shows the page"
    )
    func discardsOldReleaseAnswersAndRetriesTheCurrentRequest() async throws {
        let head = DetailFeed<BridgeAlbumHead>()
        let choices = KeyedDetailFeed<
            BridgeAlbumReleaseChoices, BridgeAlbumDetailRequest
        >()
        let releases = KeyedDetailFeed<
            BridgeRelease, BridgeAlbumDetailRequest
        >()
        let tracks = KeyedDetailFeed<
            BridgeAlbumTrackList, BridgeAlbumDetailRequest
        >()
        let reader = AlbumPageReader(
            library: Library(
                albumPageReads: AlbumPageReads(
                    albumHead: { head.query() },
                    albumReleaseChoices: { choices.query() },
                    albumRelease: { releases.query() },
                    albumTrackList: { tracks.query() }
                )
            )
        )
        let old = request("old")
        let current = request("current")
        let oldPage = makeAlbumPage(releases: [makeBridgeRelease(id: "old")])
        let page = makeAlbumPage(releases: [makeBridgeRelease(id: "current")])

        reader.show(old)
        reader.show(current)
        head.emit(id: "album-1", value: oldPage.head)
        releases.emit(id: old, value: oldPage.release)
        choices.emit(id: current, value: nil)
        tracks.emit(id: current, value: nil)
        releases.emit(id: current, value: nil)
        try await Wait.until { reader.state.delivered }

        #expect(reader.state.value == nil)
        #expect(reader.isMissing)
        #expect(releases.opened == 1)

        releases.emitError()
        try await Wait.until { reader.state.error != nil }

        reader.retry()
        head.emit(read: 1, id: "album-1", value: page.head)
        choices.emit(read: 1, id: current, value: page.choices)
        tracks.emit(read: 1, id: current, value: page.trackList)
        releases.emit(read: 1, id: current, value: page.release)
        try await Wait.until { reader.state.value != nil }

        #expect(reader.state.value == page)
        #expect(reader.state.error == nil)
    }

    private func request(_ releaseId: String) -> BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: "album-1",
            chosenReleaseId: releaseId,
            trackId: nil
        )
    }
}
