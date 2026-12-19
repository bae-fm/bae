import BaeKit
import BaeKitViews
import SwiftUI

@testable import ReleaseEditing
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    public static let macAlbumPickerScenes: [ShotScene] = [
        albumPickerScene("mac.component.album-picker.new-album", .new),
        albumPickerScene(
            "mac.component.album-picker.library-album",
            libraryAlbum
        ),
        albumPickerScene(
            "mac.component.album-picker.off",
            .new,
            canEdit: false
        ),
        albumPickerScene(
            "mac.component.album-picker.open-on-a-library-album",
            libraryAlbum,
            open: true
        ),
        albumPickerScene(
            "mac.component.album-picker.open-on-a-new-album",
            .new,
            open: true
        ),
        albumPickerScene(
            "mac.component.album-picker.open-on-a-picked-album",
            pickedAlbum,
            open: true
        ),
    ]

    /// A library album the person picked over the release's own.
    private static let pickedAlbum = BridgeDraftAlbum.picked(
        albumId: "album-small-hours",
        line: .titleAndPeople(
            title: "Small Hours",
            artistLine: .named("Tomas Brell")
        )
    )

    /// The pop-up of `albumOptions` drawn open in place, its first line on
    /// the pop-up's line: `x` and `y` are where the pop-up's top left is,
    /// in the frame the menu is drawn over.
    static func albumMenu(
        _ album: BridgeDraftAlbum,
        x: CGFloat,
        y: CGFloat
    ) -> some View {
        let menu = MacMenu(
            MacAlbumPicker.albumOptions(album),
            selection: MacAlbumPicker.Choice.standing,
            select: { _ in }
        )
        return MacMenuInPlace(
            { menu.entries },
            highlighted: menu.chosen,
            kind: .popUp
        )
        .offset(x: x - 31, y: y - 6)
    }

    private static func albumPickerScene(
        _ id: String,
        _ album: BridgeDraftAlbum,
        open: Bool = false,
        canEdit: Bool = true
    ) -> ShotScene {
        component(
            id,
            width: 384,
            height: open ? 146 : 40
        ) {
            ZStack(alignment: .topLeading) {
                // The editor disables the picker with the card around it.
                MacAlbumPicker(
                    album: album,
                    actions: inertAlbumActions
                )
                .disabled(!canEdit)
                .frame(width: 380, alignment: .leading)
                // The board's cell sets the picker in by the compact space.
                .padding(.top, ThemeSpace.compact)
                if open {
                    albumMenu(album, x: 47, y: ThemeSpace.compact)
                }
            }
        }
    }
}
