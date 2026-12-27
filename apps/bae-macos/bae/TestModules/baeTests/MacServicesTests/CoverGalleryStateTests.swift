import BaeKit
import BaeKitServices
import Foundation
import Testing

@testable import BaeKitTests
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

@MainActor
@Suite("Cover gallery state")
struct CoverGalleryStateTests {
    @Test("a focused picture is read, and a failed lookup states its cause")
    func aFocusedPictureIsReadAndAFailedLookupIsStated() async throws {
        let key = Data("candidate".utf8)
        let reads =
            KeyedDetailFeed<BridgeCoverGallery, GalleryRequest<Data>>()
        let state = CoverGalleryState(
            owner: .candidate(key: key, open: { reads.query() }),
            refresh: {
                throw BridgeError.Diagnostic(
                    category: .network,
                    detail: "offline"
                )
            },
            counting: nil
        )
        defer { state.cancel() }

        await state.open()
        reads.emit(
            id: GalleryRequest(key),
            value: BridgeCoverGallery(
                catalogLinked: true,
                groups: [],
                showsStrip: false,
                keepsDiscogsLine: false,
                shown: nil
            )
        )
        try await Wait.until { state.content != nil }

        #expect(state.content?.catalogLinked == true)
        #expect(!state.isRefreshing)
        let failure = try #require(state.failure)
        #expect(failure.line.hasPrefix("Failed to load covers: "))

        let focused = BridgeCoverKey.file(fileId: "front")
        state.focus(focused)
        let request = GalleryRequest(key, focus: focused)
        #expect(reads.requested == [GalleryRequest(key), request])
        reads.emit(id: request, value: nil)
        try await Wait.until { state.content == nil }

        #expect(
            state.readFailure?.line
                == "This release is no longer in the library."
        )
    }
}
