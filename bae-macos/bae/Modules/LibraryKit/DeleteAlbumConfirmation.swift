import BaeKit
import BaeKitViews
import SwiftUI

/// The alert that asks before an album is deleted: what goes with it, what
/// stays, and that it can't be undone. It shows while `albumId` names an
/// album; Delete hands that album to `onDelete`, and either button clears
/// `albumId`.
struct DeleteAlbumConfirmation: ViewModifier {
    @Binding
    var albumId: String?
    let onDelete: (String) -> Void

    func body(content: Content) -> some View {
        content.macAlert(item: $albumId) { albumId in
            Self.alert { onDelete(albumId) }
        }
    }

    /// The alert; Delete runs `onDelete`.
    static func alert(
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Delete album"),
                message: String(
                    localized:
                        "bae will permanently delete every release of this album from your devices and the cloud, and keep the original files in your folders."
                )
            ),
            [
                MacAlertButton(
                    String(localized: "Delete"),
                    role: .destructive,
                    action: onDelete
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}

/// The alert that asks before one release of an album is deleted.
public enum DeleteReleaseConfirmation {
    /// The alert; Delete runs `onDelete`.
    public static func alert(
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Delete release"),
                message: String(
                    localized:
                        "bae will permanently delete this release from your devices and the cloud, and keep the original files in your folders."
                )
            ),
            [
                MacAlertButton(
                    String(localized: "Delete"),
                    role: .destructive,
                    action: onDelete
                ),
                MacAlertButton(String(localized: "Cancel"), role: .cancel),
            ]
        )
    }
}

extension View {
    /// Ask before deleting the album `albumId` names; see
    /// `DeleteAlbumConfirmation`.
    public func deleteAlbumConfirmation(
        albumId: Binding<String?>,
        onDelete: @escaping (String) -> Void
    ) -> some View {
        modifier(DeleteAlbumConfirmation(albumId: albumId, onDelete: onDelete))
    }
}
