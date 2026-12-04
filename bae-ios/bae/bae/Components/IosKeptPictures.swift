import BaeKit
import SwiftUI

/// The person's kept pictures in the editor: a round tile for each of the
/// person's own copies, which sync and show offline, with the main picture's
/// Main chip and the accent ring, then Browse sources…, which opens the
/// pictures screen, and Add picture…, which `add` runs.
struct IosKeptPictures<Add: View>: View {
    let pictures: [BridgePersonPicture]
    let browse: () -> Void
    /// The Add picture… control, which opens the system's photo picker.
    private let add: Add

    @Environment(\.accentChoice)
    private var accent

    /// A tile's side, and the ring's width around the main one.
    private static var tileSize: CGFloat { 64 }
    private static var ringWidth: CGFloat { 3 }

    init(
        pictures: [BridgePersonPicture],
        browse: @escaping () -> Void,
        @ViewBuilder add: () -> Add
    ) {
        self.pictures = pictures
        self.browse = browse
        self.add = add()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            HStack(spacing: ThemeSpace.group) {
                ForEach(pictures) { picture in
                    tile(picture)
                }
            }
            HStack(spacing: ThemeSpace.related) {
                IosButton(Text("Browse sources…"), kind: .tinted, action: browse)
                add
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func tile(_ picture: BridgePersonPicture) -> some View {
        Artwork(picture.image.map(ImageContent.libraryImage), round: true)
            .frame(width: Self.tileSize, height: Self.tileSize)
            .overlay {
                if picture.isMain {
                    Circle()
                        .inset(by: -Self.ringWidth / 2)
                        .stroke(Theme.accent, lineWidth: Self.ringWidth)
                }
            }
            .overlay(alignment: .bottomLeading) {
                if picture.isMain {
                    Text("Main")
                        .themeText(.chip)
                        .foregroundStyle(Theme.onFill)
                        .padding(.horizontal, ThemeSpace.compact)
                        .padding(.vertical, ThemeSpace.line)
                        .background(
                            accent.buttonColor,
                            in: .rect(cornerRadius: ThemeRadius.chip)
                        )
                        .padding(ThemeSpace.compact)
                }
            }
            .accessibilityElement(children: .combine)
            .accessibilityLabel(picture.isMain ? Text("Main picture") : Text("Picture"))
    }
}
