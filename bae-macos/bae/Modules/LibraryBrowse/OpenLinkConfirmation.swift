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
                Text("Open link?"),
                message: Text("The link goes to \(link.url)")
            ),
            [
                MacAlertButton(Text("Cancel"), role: .cancel),
                MacAlertButton(Text("Open"), action: onOpen),
            ]
        )
    }
}
