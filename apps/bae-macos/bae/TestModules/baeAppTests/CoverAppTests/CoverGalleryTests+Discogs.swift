import BaeKit
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Discogs' data notice on the Change cover sheet and its lightbox.
extension CoverGalleryTests {
    @Test(
        "Discogs' data notice ends the Discogs section and stands under the preview, and opens the page",
        AppHost.foreground
    )
    func theDiscogsNoticeOpensThePageWithThePictures() async throws {
        let page = try #require(Self.discogsPage)
        try await HostedCoverSheet.open(
            [HostedCoverSheet.file("front.png", isCover: true)],
            discogsPage: page
        ) { sheet in
            let notices = try sheet.component.elements()
                .filter { $0.names.contains(bridgeDiscogsDataNotice()) }
                .sorted { $0.x < $1.x }
            try #require(notices.count == 2)
            // The section's is under its picture, left of the preview's.
            let tile = try sheet.tile("front.png")
            #expect(notices[0].y >= tile.y + tile.height)
            #expect(try !sheet.shows("Discogs"), "no source under the name")

            try await sheet.component.interact(
                .coverSheet(.clickDiscogsNotice),
                callNames: []
            ) {
                try HostedInput.click(
                    at: notices[0].center(in: sheet.window),
                    in: sheet.window
                )
            }
            #expect(sheet.openedLinks.addresses == [page])
        }
    }

    @Test(
        "The lightbox of a Discogs picture shows Discogs' data notice",
        AppHost.foreground
    )
    func theLightboxOfADiscogsPictureHasTheNotice() async throws {
        try await HostedCoverSheet.open(
            [HostedCoverSheet.file("front.png", isCover: true)],
            opensOn: .file(fileId: "front.png"),
            discogsPage: Self.discogsPage
        ) { sheet in
            let panel = try await LayerPanels.top(sheet.modals)
            try await sheet.component.settle()
            #expect(
                try sheet.elements(of: panel)
                    .contains { $0.names.contains(bridgeDiscogsDataNotice()) }
            )
        }
    }

    @Test(
        "Discogs' pictures with no page have no data notice",
        AppHost.foreground
    )
    func discogsPicturesWithoutAPageHaveNoNotice() async throws {
        try await HostedCoverSheet.open(
            [
                HostedCoverSheet.discogsCover,
                HostedCoverSheet.file("front.png"),
            ],
            fromDiscogs: true
        ) { sheet in
            let elements = try sheet.component.elements()
            #expect(
                !elements.contains {
                    $0.names.contains(bridgeDiscogsDataNotice())
                }
            )
            #expect(try sheet.shows("Discogs"), "the source under the name")
        }
    }

    private static let discogsPage = URL(
        string: "https://www.discogs.com/release/1"
    )
}
