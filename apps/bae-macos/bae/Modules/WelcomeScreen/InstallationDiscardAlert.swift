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
            message: keepingLastWordsTogether(
                String(
                    localized:
                        "It did not finish, and this Mac cannot read what it saved. Discarding removes it from this Mac. The library in the cloud is not touched."
                )
            )
        ),
        [
            MacAlertButton(String(localized: "Discard"), role: .destructive),
            MacAlertButton(String(localized: "Cancel"), role: .cancel),
        ]
    )

    /// `message` with a no-break space between its last two words, in each
    /// language: `NSAlert` leaves one word alone on the last line of a message
    /// this long.
    private static func keepingLastWordsTogether(_ message: String) -> String {
        guard let space = message.lastIndex(of: " ") else { return message }
        return message.replacingCharacters(in: space...space, with: "\u{00a0}")
    }
}
