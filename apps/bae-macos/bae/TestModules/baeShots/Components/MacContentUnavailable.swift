import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacContentUnavailable`, one shot for each row of its preview: the
    /// title alone, then the line under it, then the actions under both.
    public static let macContentUnavailableScenes: [ShotScene] = [
        contentUnavailable("mac.component.content-unavailable.title") {
            MacContentUnavailable(title: "No albums")
        },
        contentUnavailable("mac.component.content-unavailable.description") {
            MacContentUnavailable(
                title: "No albums",
                description: "Import some music to get started"
            )
        },
        contentUnavailable("mac.component.content-unavailable.actions") {
            MacContentUnavailable(
                title: "No albums",
                description: "Import some music to get started"
            ) {
                MacButton("Import folder…") {}
                MacButton("Add Discogs key…") {}
            }
        },
    ]

    /// One row of the preview: a pane the wide cell's 842 points across and
    /// 240 high, the least the board's message takes, with the message
    /// centred in it.
    private static func contentUnavailable<Content: View>(
        _ id: String,
        @ViewBuilder _ message: @escaping @MainActor () -> Content
    ) -> ShotScene {
        component(id, width: 842, height: 240) {
            message()
                .frame(width: 842, height: 240)
        }
    }
}
