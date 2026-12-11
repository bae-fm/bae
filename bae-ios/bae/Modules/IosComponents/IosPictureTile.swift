import BaeKit
import BaeKitViews
import SwiftUI

/// One picture of a person at `size` points across, with a chip at its
/// foot: Main on the picture the person's page shows, in the accent's fill,
/// else `chip`, which says where the picture is from, on the scrim. The
/// picture is `picture`, which draws square.
struct IosPictureTile<Picture: View>: View {
    @CountsBody(IosPictureTile.self)
    private var countsBody

    let size: CGFloat
    var isMain = false
    var chip: Text?
    private let picture: Picture

    @Environment(\.accentChoice)
    private var accent

    init(
        size: CGFloat,
        isMain: Bool = false,
        chip: Text? = nil,
        @ViewBuilder picture: () -> Picture
    ) {
        self.size = size
        self.isMain = isMain
        self.chip = chip
        self.picture = picture()
    }

    var body: some View {
        picture
            .frame(width: size, height: size)
            .overlay(alignment: .bottomLeading) {
                if isMain {
                    label(Text("Main"), fill: accent.fillColor, text: accent.onAccentFillColor)
                }
                else if let chip {
                    label(chip, fill: Theme.scrim, text: Theme.onFill)
                }
            }
            .countsLayout(countsBody)
    }

    private func label(_ words: Text, fill: Color, text: Color) -> some View {
        words
            .themeText(.chip)
            .foregroundStyle(text)
            .padding(.horizontal, ThemeSpace.compact)
            .padding(.vertical, ThemeSpace.line)
            .background(fill, in: .rect(cornerRadius: ThemeRadius.chip))
            .padding(ThemeSpace.compact)
    }
}
