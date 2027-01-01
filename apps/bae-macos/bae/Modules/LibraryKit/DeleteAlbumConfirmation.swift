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
    @Environment(\.libraryHome)
    private var home

    func body(content: Content) -> some View {
        content.macAlert(item: $albumId) { albumId in
            Self.alert(home: home) { onDelete(albumId) }
        }
    }

    /// The alert, in a library kept at `home`; Delete runs `onDelete`. Where a
    /// computer keeps the library, another of the person's computers may have
    /// imported the files.
    static func alert(
        home: LibraryHome,
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Delete album"),
                message: home == .cloud
                    ? String(
                        localized:
                            "bae will permanently delete every release of this album from your devices and the cloud, and keep the original files in your folders."
                    )
                    : String(
                        localized:
                            "bae will permanently delete every release of this album from your devices, and keep the original files in the folders they were imported from."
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
    /// The alert, in a library kept at `home`; Delete runs `onDelete`. Where a
    /// computer keeps the library, another of the person's computers may have
    /// imported the files.
    public static func alert(
        home: LibraryHome,
        onDelete: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        (
            MacAlertWords(
                String(localized: "Delete release"),
                message: home == .cloud
                    ? String(
                        localized:
                            "bae will permanently delete this release from your devices and the cloud, and keep the original files in your folders."
                    )
                    : String(
                        localized:
                            "bae will permanently delete this release from your devices, and keep the original files in the folders they were imported from."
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
