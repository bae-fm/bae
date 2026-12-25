import AppKit
import BaeKit
import SwiftUI

@testable import AlbumGrid
@testable import LibraryBrowse
@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacLibraryPage`, one shot for each row of its preview.
    public static var macLibraryPageScenes: [ShotScene] {
        [
            component(
                "mac.component.library-page.opened-in-place",
                width: 842,
                height: 360
            ) {
                let store = UiStore()
                VStack(spacing: 0) {
                    HeadingAtCollapse(
                        collapse: 1,
                        content: .backAlone(
                            .init(
                                id: "album",
                                view: AnyView(
                                    MacBackButton(
                                        backTitle: "Low Tide Hours",
                                        onBack: {}
                                    )
                                )
                            )
                        )
                    )
                    .layerEnvironment { $0.environment(store) }
                    MacLibraryPage(besideList: false) {
                        PreviewSlot("The page")
                    }
                }
                .frame(height: 360)
            },
            component(
                "mac.component.library-page.beside-a-list",
                width: 842,
                height: 360
            ) {
                HStack(alignment: .top, spacing: 0) {
                    PreviewSlot("The list").frame(width: 320)
                    MacLibraryPage { PreviewSlot("The page") }
                }
            },
        ]
    }
}
