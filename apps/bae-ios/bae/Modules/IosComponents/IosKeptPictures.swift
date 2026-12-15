import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// The person's kept pictures in the editor: a round tile for each of the
/// person's own copies, which sync and show offline, with the main picture's
/// Main chip and the accent ring, then Browse sources…, which opens the
/// pictures screen, and Add picture…, which `add` runs.
public struct IosKeptPictures<Add: View>: View {
    @CountsBody(IosKeptPictures.self)
    private var countsBody

    /// The kept pictures, `nil` while the read of them has not answered.
    let pictures: [BridgePersonPicture]?
    /// Opens the pictures screen.
    let browse: () -> Void
    /// The Add picture… control, which opens the system's photo picker.
    private let add: Add

    /// A tile's side, and the ring's width around the main one.
    private static var tileSize: CGFloat { 64 }
    private static var ringWidth: CGFloat { 3 }

    public init(
        pictures: [BridgePersonPicture]?,
        browse: @escaping () -> Void,
        @ViewBuilder add: () -> Add
    ) {
        self.pictures = pictures
        self.browse = browse
        self.add = add()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            if let pictures {
                HStack(spacing: ThemeSpace.group) {
                    ForEach(pictures) { picture in
                        tile(picture)
                    }
                }
            }
            else {
                IosSpinner()
            }
            HStack(spacing: ThemeSpace.related) {
                IosButton(Text("Browse sources…"), kind: .tinted, action: browse)
                add
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }

    private func tile(_ picture: BridgePersonPicture) -> some View {
        IosPictureTile(size: Self.tileSize, isMain: picture.isMain) {
            Artwork(picture.image.map(ImageContent.libraryImage), round: true)
        }
        .overlay {
            if picture.isMain {
                Circle()
                    .inset(by: -Self.ringWidth / 2)
                    .stroke(Theme.accent, lineWidth: Self.ringWidth)
            }
        }
        .accessibilityElement(children: .combine)
    }
}
