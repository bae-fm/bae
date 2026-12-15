import BaeKit
import BaeKitViews
import SwiftUI

/// The alert the editor shows once core refuses a save because it deletes
/// tracks that have a rating, a play in the history or a playlist entry: Save
/// runs `onSave`, which saves again accepting the loss, and Cancel leaves the
/// editor as it is.
enum DropTracksConfirmation {
    /// The alert; Save runs `onSave`.
    static func alert(
        onSave: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Delete track data?"),
                message: String(
                    localized:
                        "Saving changes the release’s track layout, which deletes the current tracks’ ratings, play history and playlist entries."
                )
            ),
            [
                MacAlertButton(
                    String(localized: "Save"),
                    role: .destructive,
                    action: onSave
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}
