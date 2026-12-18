import BaeKit
import SwiftUI

@testable import AlbumPage
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacReleaseDetails`, one shot for each row of its preview: the sheet at
    /// the preview's size, a link under the pointer, the sections a release leaves out, and a release with no credits.
    public static let macReleaseDetailsScenes: [ShotScene] = [
        releaseDetails("mac.component.release-details.resting"),
        releaseDetails(
            "mac.component.release-details.a-link-under-the-pointer",
            underPointer: "Slow Morning"
        ),
        releaseDetails(
            "mac.component.release-details.sections-left-out",
            details: sparseReleaseDetails()
        ),
        releaseDetails(
            "mac.component.release-details.no-credits",
            details: releaseDetailsRow(credits: false)
        ),
    ]

    private static func releaseDetails(
        _ id: String,
        details: BridgeReleaseDetails = releaseDetailsRow(),
        underPointer: String? = nil
    ) -> ShotScene {
        // The preview's cell holds the large sheet under its top margin.
        let top = ThemeSpace.page + ThemeSpace.inline
        return component(
            id,
            width: 1_100,
            height: 780 + top,
            images: coverGalleryImages()
        ) {
            MacReleaseDetails(
                details: details,
                pointerOver: underPointer,
                onDone: {},
                onOpen: { _ in },
                onOpenWork: { _ in }
            )
            .frame(width: 1_100, height: 780)
            .padding(.top, top)
        }
    }
}
