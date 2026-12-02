import BaeKit
import SwiftUI

/// One picture of a person: a round tile of the picture 72 points across.
/// `isMain` puts the Main chip on the picture the person's page shows and
/// rings the tile in the accent.
struct PictureTile: View {
    let image: BridgeImageRef?
    var isMain = false

    private static var size: CGFloat { 72 }

    var body: some View {
        Artwork(imageRef: image, pointSize: Self.size, cornerRadius: nil)
            .frame(width: Self.size, height: Self.size)
            .clipShape(Circle())
            .overlay(alignment: .bottom) {
                if isMain {
                    Text("Main")
                        .themeText(.detail)
                        .foregroundStyle(Theme.onFill)
                        .padding(.horizontal, ThemeSpace.related)
                        .background(Theme.accent, in: Capsule())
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
