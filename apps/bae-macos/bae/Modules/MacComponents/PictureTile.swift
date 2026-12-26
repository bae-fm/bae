import BaeKit
import BaeKitViews
import SwiftUI

/// One picture of a person: a tile of the picture, 72 points across unless
/// `size` says another, round when `round` and else the artwork's rounded
/// square. `isMain` puts the Main chip on the picture the
/// person's page shows; another `chip` says where the picture came from.
/// A selected tile has `selectionRing` behind it, outside any button that
/// holds the tile, so the button's box stays the tile's.
public struct PictureTile: View {
    @CountsBody(PictureTile.self)
    private var countsBody

    let image: BridgeImageRef?
    var isMain = false
    var round = false
    var size = Self.defaultSize
    var chip: LocalizedStringKey?
    /// What a screen reader calls the picture, for a tile that sits in no
    /// control that names it.
    var name: LocalizedStringKey?
    @Environment(\.accentChoice)
    private var accent

    public init(
        image: BridgeImageRef?,
        isMain: Bool = false,
        round: Bool = false,
        size: CGFloat = Self.defaultSize,
        chip: LocalizedStringKey? = nil,
        name: LocalizedStringKey? = nil
    ) {
        self.image = image
        self.isMain = isMain
        self.round = round
        self.size = size
        self.chip = chip
        self.name = name
    }

    /// The chip a tile of these values shows, which a button around the tile
    /// reads to VoiceOver as its value.
    public static func chipLabel(
        isMain: Bool,
        chip: LocalizedStringKey?
    ) -> LocalizedStringKey? {
        isMain ? "Main" : chip
    }

    /// The side of a tile that names no size.
    public static let defaultSize: CGFloat = 72

    /// How far the selection ring reaches outside the tile.
    public static let ring: CGFloat = 3

    public var body: some View {
        picture
            .pictureTileFace(
                round: round,
                chip: Self.chipLabel(isMain: isMain, chip: chip),
                accent: isMain ? accent : nil
            )
            // The chip reads right after its picture, before whatever sits
            // beside the tile.
            .accessibilityElement(children: .contain)
            .countsLayout(countsBody)
    }

    /// The artwork, which a named tile reads as one picture of that name, and
    /// the main one as selected.
    @ViewBuilder
    private var picture: some View {
        let artwork = Artwork(
            imageRef: image,
            pointSize: size,
            cornerRadius: nil
        )
        .frame(width: size, height: size)
        if let name {
            artwork
                .accessibilityElement(children: .ignore)
                .accessibilityAddTraits(
                    isMain ? [.isImage, .isSelected] : .isImage
                )
                .accessibilityLabel(Text(name))
                // Before the chip over it, which would otherwise read first.
                .accessibilitySortPriority(1)
        }
        else {
            artwork
        }
    }
}

extension View {
    /// A picture cut to a picture tile's outline, with `chip` in its bottom
    /// leading corner: on the accent's fill where `accent` names one, as the
    /// Main chip is, and else on the scrim. A picture that has no
    /// `BridgeImageRef`, such as a source's, takes a tile's face this way.
    public func pictureTileFace(
        round: Bool,
        chip: LocalizedStringKey?,
        accent: AccentChoice? = nil
    ) -> some View {
        clipShape(PictureTileShape(round: round))
            .overlay(alignment: .bottomLeading) {
                if let chip {
                    Text(chip)
                        .themeText(.chip)
                        .foregroundStyle(
                            accent?.onAccentFillColor ?? Theme.onFill
                        )
                        .padding(.vertical, ThemeSpace.line)
                        .padding(.horizontal, ThemeSpace.compact)
                        .background(
                            accent.map { AnyShapeStyle($0.fillColor) }
                                ?? AnyShapeStyle(Theme.scrim),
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
    /// not `selected`.
    public static func selectionRing(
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
