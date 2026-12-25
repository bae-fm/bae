import AppKit
import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacBrowseSplit`: the list and the page's card, each a plain slot.
    public static var macBrowseSplitScenes: [ShotScene] {
        [
            component(
                "mac.component.browse-split.default",
                width: 1_000,
                height: 360
            ) {
                MacBrowseSplit {
                    PreviewSlot("List")
                } detail: {
                    PreviewSlot("Page")
                }
                // The main window draws its background behind the list.
                .background(alignment: .leading) {
                    Rectangle()
                        .fill(Theme.background)
                        .frame(
                            width: MacBrowseSplit<PreviewSlot, PreviewSlot>
                                .listWidth
                        )
                }
            }
        ]
    }
}
