import BaeKit
import BaeKitViews
import SwiftUI

/// The confirmation to discard an unfinished join this Mac can't read: it
/// leaves this Mac, and the library in the cloud stays as it is.
@MainActor
enum InstallationDiscardAlert {
    static let confirmation: (MacAlertWords, [MacAlertButton]) = (
        MacAlertWords(
            String(localized: "Discard the unfinished join?"),
            message: String(
                localized:
                    "It did not finish, and this Mac cannot read what it saved. Discarding removes it from this Mac. The library in the cloud is not touched."
            )
        ),
        [
            MacAlertButton(String(localized: "Discard"), role: .destructive),
            MacAlertButton(String(localized: "Cancel"), role: .cancel),
        ]
    )
}
