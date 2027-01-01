import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import SwiftUI

/// The alerts of removing a library from where libraries are listed: the
/// confirmation, and the failure of the count before it or of the removal.
@MainActor
enum LibraryRemovalAlerts {
    /// Asks to end `library`, naming it. When the bridge counted changes this
    /// Mac hasn't sent, the message leads with a warning.
    static func confirmation(
        for library: BridgeLibrary,
        losing loss: RemovalLoss
    ) -> (MacAlertWords, [MacAlertButton]) {
        let ending = LibraryRemovalConfirmation.Ending(of: library)
        let message = LibraryRemovalConfirmation.message(
            for: library,
            losing: loss
        )
        return (
            MacAlertWords(
                LibraryRemovalConfirmation.title(for: library),
                message: LibraryRemovalConfirmation.warnsOfUnsent(
                    loss,
                    removing: library
                )
                    ? String(
                        localized: "Unsent changes will be lost. \(message)",
                        comment:
                            "Removing a library: the confirmation's message when this Mac holds changes it has not sent. %@ is the rest of the message"
                    )
                    : message
            ),
            [
                // Removing loses nothing (the library stays in its storage), so
                // it is the plain default button; only Delete, which deletes
                // the last copy or the one other devices sync with, is red.
                MacAlertButton(
                    ending.action,
                    role: ending == .delete ? .destructive : .regular
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }

    /// Says why the count or the removal of `failed.library` failed, with
    /// Retry first and Cancel; with OK alone when core says retrying can't
    /// get past it.
    static func failure(_ failed: FailedRemoval) -> (
        MacAlertWords, [MacAlertButton]
    ) {
        let words = MacAlertWords(
            String(localized: "Could not remove \(failed.library.title)"),
            message: failed.error.line,
            statesFailure: true
        )
        guard failed.error.offersRetry else {
            return (words, [MacAlertButton(String(localized: "OK"))])
        }
        return (
            words,
            [
                MacAlertButton(String(localized: "Retry")),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
