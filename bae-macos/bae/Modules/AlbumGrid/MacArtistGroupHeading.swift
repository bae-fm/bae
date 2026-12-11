import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// The artist's picture and name over their albums in the grouped album
/// grid; it opens the artist. The picture is the artist list's:
/// `ThemeSize.rowArtwork` wide with the artwork corner, and the missing
/// artwork when the artist has no picture.
///
/// `pinned` draws the strip the grid keeps under the library's heading while
/// the artist's albums scroll: a smaller picture, the name in the strong type
/// and a hairline under it, on the screen's colour.
struct MacArtistGroupHeading: View {
    @CountsBody(MacArtistGroupHeading.self)
    private var countsBody

    let name: String
    let picture: BridgeImageRef?
    var pinned = false
    /// Opens the artist.
    var open: () -> Void = {}

    /// The pinned strip's picture.
    static let pinnedPicture: CGFloat = 24

    var body: some View {
        Group {
            if pinned {
                strip
            }
            else {
                full
            }
        }
        .contentShape(.rect)
        .onTapGesture(perform: open)
        .accessibilityAction(.default, open)
        .countsLayout(countsBody)
    }

    private var full: some View {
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
            // The heading holds the name as its text, as the board
            // draws it, and not as the heading's own label.
            VStack {
                Text(verbatim: name)
                    .themeText(.rowTitle)
                    .lineLimit(1)
            }
            .accessibilityElement(children: .contain)
            .accessibilityAddTraits(.isHeader)
        }
        .padding(.horizontal, ThemeSpace.compact)
        // The covers start `ThemeSpace.edge` closer than the grid's row gap.
        .padding(.bottom, -ThemeSpace.edge)
    }

    private var strip: some View {
        HStack(spacing: ThemeSpace.related) {
            Artwork(
                imageRef: picture,
                pointSize: Self.pinnedPicture,
                cornerRadius: nil
            )
            .frame(width: Self.pinnedPicture, height: Self.pinnedPicture)
            .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
            Text(verbatim: name)
                .themeText(.strong)
                .lineLimit(1)
            Spacer(minLength: 0)
        }
        .padding(.horizontal, ThemeSpace.edge + ThemeSpace.compact)
        .padding(.vertical, ThemeSpace.related)
        .background(Theme.background)
        .overlay(alignment: .bottom) {
            Rectangle()
                .fill(Theme.hairline)
                .frame(height: ThemeSpace.hairline)
        }
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isButton)
    }
}
