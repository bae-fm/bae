import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// The alert the editor shows once core refuses a save because it deletes
/// tracks that have a rating, a play in the history or a playlist entry.
/// The modifier reads the question so dismissing it leaves the card alone.
struct DropTracksConfirmation: ViewModifier {
    @Bindable
    var session: ReleaseMetadataEditSession
    /// Where the editor is, which the save reads as it ends.
    let presence: ScreenPresence
    let uiStore: UiStore
    let onSaved: @MainActor @Sendable (String) -> Void

    func body(content: Content) -> some View {
        content.macAlert(isPresented: $session.asksToDeleteTrackData) {
            let (presence, uiStore) = (presence, uiStore)
            return Self.alert {
                session.save(
                    acceptingTrackDataLoss: true,
                    presence: presence,
                    uiStore: uiStore,
                    onSuccess: onSaved
                )
            }
        }
    }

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
