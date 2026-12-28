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

    @Test("a failed read or lookup of the gallery is logged")
    func aFailedReadOrLookupOfTheGalleryIsLogged() async throws {
        let logged = LogCapture()
        let reads =
            KeyedDetailFeed<BridgeCoverGallery, GalleryRequest<Data>>()
        let state = CoverGalleryState(
            owner: .candidate(
                key: Data("candidate".utf8),
                open: { reads.query() }
            ),
            refresh: {
                throw BridgeError.Diagnostic(
                    category: .internal,
                    detail: "the lookup broke"
                )
            },
            counting: nil
        )
        defer { state.cancel() }

        // The read's task starts here, so it logs to the capture too.
        await LogCapture.$current.withValue(logged) {
            await state.open()
        }
        reads.emitError()
        try await Wait.until { state.readFailure != nil }

        for cause in ["the lookup broke", "detail load failed"] {
            #expect(
                logged.lines.contains {
                    $0.hasPrefix("error [CoverGalleryState] ")
                        && $0.contains(cause)
                },
                "\(logged.lines)"
            )
        }
    }
}
