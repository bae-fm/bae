import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacReleaseDetails`, one shot for each row of its preview: the sheet at
    /// the preview's size, a link under the pointer, a name with no page,
    /// the sections a release leaves out, and a release with no credits.
    static let macReleaseDetailsScenes: [ShotScene] = [
        releaseDetails("mac.component.release-details.resting"),
        releaseDetails(
            "mac.component.release-details.a-link-under-the-pointer",
            underPointer: "Slow Morning"
        ),
        releaseDetails(
            "mac.component.release-details.a-name-with-no-page",
            details: releaseDetailsRow(withoutPage: "Northlight String Quartet")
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
        component(id, width: 1_100, height: 780) {
            MacReleaseDetailsView(
                details: details,
                onDone: {},
                onOpen: { _ in },
                onOpenWork: { _ in }
            )
            .environment(\.pointerOverLink, underPointer)
        }
    }
}
