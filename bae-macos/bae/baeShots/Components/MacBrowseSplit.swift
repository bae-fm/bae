import AppKit
import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// `MacBrowseSplit`: the list and the page's card, each a plain slot.
    public static let macBrowseSplitScenes: [ShotScene] = [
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
        }
    ]
}
