import BaeKit
import SwiftUI

/// The artist's picture, name and album count over their albums in the
/// grouped album grid. The picture is the artist list's: `ThemeSize.rowArtwork`
/// wide with the artwork corner, and the missing artwork when the artist has
/// no picture.
struct MacArtistGroupHeading: View {
    @CountsBody(MacArtistGroupHeading.self)
    private var countsBody

    let name: String
    let picture: BridgeImageRef?
    let countLabel: BridgeCountLabel

    var body: some View {
        HStack(spacing: ThemeSpace.group) {
            Artwork(
                imageRef: picture,
                pointSize: ThemeSize.rowArtwork,
                cornerRadius: nil
            )
            .frame(
                width: ThemeSize.rowArtwork,
                height: ThemeSize.rowArtwork
            )
            .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
            VStack(alignment: .leading, spacing: ThemeSpace.line) {
                // The heading holds the name as its text, as the board
                // draws it, and not as the heading's own label.
                VStack {
                    Text(verbatim: name)
                        .themeText(.rowTitle)
                        .lineLimit(1)
                }
                .accessibilityElement(children: .contain)
                .accessibilityAddTraits(.isHeader)
                Text(verbatim: countLabel.localizedLine)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .lineLimit(1)
            }
        }
        .padding(.horizontal, ThemeSpace.compact)
        // The covers start `ThemeSpace.edge` closer than the grid's row gap.
        .padding(.bottom, -ThemeSpace.edge)
        .countsLayout(countsBody)
    }
}
