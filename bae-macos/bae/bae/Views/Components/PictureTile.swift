import BaeKit
import SwiftUI

/// One picture of a person: a tile of the picture, 72 points across unless
/// `size` says another, round when `round` and else the artwork's rounded
/// square. `isMain` puts the Main chip on the picture the
/// person's page shows; another `chip` says where the picture came from.
/// `selected` rings the tile in the accent; a tile inside a button leaves it
/// off and a stack around the button takes `pictureTileRing`, so the
/// button's box stays the tile's.
struct PictureTile: View {
    let image: BridgeImageRef?
    var isMain = false
    var round = false
    var selected = false
    var size: CGFloat = 72
    var chip: LocalizedStringKey?
    @Environment(\.accentChoice)
    private var accent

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

    /// How far the selection ring reaches outside the tile.
    static let ring: CGFloat = 3

    var body: some View {
        Artwork(imageRef: image, pointSize: size, cornerRadius: nil)
            .frame(width: size, height: size)
            .clipShape(PictureTileShape(round: round))
            .pictureTileRing(selected, round: round)
            .overlay(alignment: .bottomLeading) {
                if let label {
                    Text(label)
                        .themeText(.chip)
                        .foregroundStyle(
                            isMain ? accent.onAccentFillColor : Theme.onFill
                        )
                        .padding(.vertical, ThemeSpace.line)
                        .padding(.horizontal, ThemeSpace.compact)
                        .background(
                            isMain
                                ? AnyShapeStyle(accent.fillColor)
                                : AnyShapeStyle(Theme.scrim),
                            in: RoundedRectangle(cornerRadius: ThemeRadius.chip)
                        )
                        .padding([.leading, .bottom], ThemeSpace.compact)
                }
            }
    }
}

extension View {
    /// The selection ring of a picture tile of the shape `round` names: the
    /// accent, `PictureTile.ring` wide, just outside the tile and under what
    /// the tile draws, hidden while the tile is not `selected`.
    func pictureTileRing(_ selected: Bool, round: Bool) -> some View {
        background {
            PictureTileShape(round: round)
                .inset(by: -PictureTile.ring / 2)
                .stroke(Theme.accent, lineWidth: PictureTile.ring)
                .opacity(selected ? 1 : 0)
                .accessibilityHidden(true)
        }
    }
}

/// A picture tile's outline: a circle, or the artwork's rounded square. An
/// inset outline keeps its corners concentric with the tile's.
struct PictureTileShape: InsettableShape {
    let round: Bool
    private var inset: CGFloat = 0

    init(round: Bool) {
        self.round = round
    }

    func path(in rect: CGRect) -> Path {
        let box = rect.insetBy(dx: inset, dy: inset)
        return round
            ? Circle().path(in: box)
            : RoundedRectangle(
                cornerRadius: max(0, ThemeRadius.artwork - inset)
            )
            .path(in: box)
    }

    func inset(by amount: CGFloat) -> Self {
        var shape = self
        shape.inset += amount
        return shape
    }
}
