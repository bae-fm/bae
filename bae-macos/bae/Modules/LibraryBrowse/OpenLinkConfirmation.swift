import BaeKit
import BaeKitViews
import SwiftUI

/// The alert that asks before a link to another site opens.
enum OpenLinkConfirmation {
    static func alert(
        for link: BridgeWebLink,
        onOpen: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Open link?"),
                message: String(localized: "The link goes to \(link.url)")
            ),
            [
                MacAlertButton(String(localized: "Open"), action: onOpen),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
