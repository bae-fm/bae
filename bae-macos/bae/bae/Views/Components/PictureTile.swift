import BaeKit
import SwiftUI

/// One picture of a person: a round tile of the picture, 72 points across
/// unless `size` says another. `isMain` puts the Main chip on the picture the
/// person's page shows and rings the tile in the accent; another `chip` says
/// where the picture came from.
struct PictureTile: View {
    let image: BridgeImageRef?
    var isMain = false
    var size: CGFloat = 72
    var chip: LocalizedStringKey?

    /// The chip the tile shows: Main on the main picture, else `chip`.
    private var label: LocalizedStringKey? {
        Self.chipLabel(isMain: isMain, chip: chip)
    }

    /// The chip a tile of these values shows, which a button around the tile
    /// reads to VoiceOver as its value.
    static func chipLabel(
        isMain: Bool,
        chip: LocalizedStringKey?
    ) -> LocalizedStringKey? {
        isMain ? "Main" : chip
    }

    var body: some View {
        Artwork(imageRef: image, pointSize: size, cornerRadius: nil)
            .frame(width: size, height: size)
            .clipShape(Circle())
            .overlay(alignment: .bottom) {
                if let label {
                    Text(label)
                        .themeText(.detail)
                        .foregroundStyle(Theme.onFill)
                        .padding(.horizontal, ThemeSpace.related)
                        .background(
                            isMain ? Theme.accent : Theme.scrim,
                            in: Capsule()
                        )
                        .padding(.bottom, ThemeSpace.inline)
                }
            }
            .overlay {
                if isMain {
                    Circle().strokeBorder(Theme.accent, lineWidth: 2)
                }
            }
    }
}
