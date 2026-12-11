import BaeKit
import BaeKitViews
import SwiftUI

/// The alert that asks before bae deletes a playlist, and says that bae
/// deletes it from every device and keeps its tracks in the library.
enum DeletePlaylistConfirmation {
    /// The alert for the playlist named `name`; Delete runs `onDelete`.
    static func alert(
        name: String,
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                // This alert has its own key because the library deletion
                // alert also says "Delete %@?" in English, and other languages
                // translate the two titles differently.
                Text(
                    LocalizedStringResource(
                        "playlist.delete.title",
                        defaultValue: "Delete \(name)?",
                        comment:
                            "Playlist deletion: title of the alert that asks before the owner deletes a playlist, naming it. %@ is the playlist's name"
                    )
                ),
                message: Text(
                    "bae will delete this playlist from every device. Its tracks stay in the library."
                )
            ),
            [
                MacAlertButton(
                    Text("Delete"),
                    role: .destructive,
                    action: onDelete
                ),
                MacAlertButton(Text("Cancel"), role: .cancel),
            ]
        )
    }
}
