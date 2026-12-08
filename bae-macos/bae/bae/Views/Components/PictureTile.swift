import BaeKit
import SwiftUI

/// One picture of a person: a tile of the picture, 72 points across unless
/// `size` says another, round when `round` and else the artwork's rounded
/// square. `isMain` puts the Main chip on the picture the
/// person's page shows; another `chip` says where the picture came from.
/// `selected` rings the tile in the accent; a tile inside a button leaves it
/// off and draws `selectionRing` behind the button.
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
            // Under the chip, as the board draws it.
            .background {
                Self.selectionRing(selected, round: round, size: size)
            }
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

extension PictureTile {
    /// The selection ring of a `size` tile of the shape `round` names: the
    /// accent, `ring` wide, just outside the tile, hidden while the tile is
    /// not `selected`. A view a button holds draws it behind the button, as
    /// a sibling, so the button's box stays the tile's.
    static func selectionRing(
        _ selected: Bool,
        round: Bool,
        size: CGFloat
    ) -> some View {
        PictureTileShape(round: round)
            .inset(by: -ring / 2)
            .stroke(Theme.accent, lineWidth: ring)
            .frame(width: size, height: size)
            .opacity(selected ? 1 : 0)
            .accessibilityHidden(true)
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
