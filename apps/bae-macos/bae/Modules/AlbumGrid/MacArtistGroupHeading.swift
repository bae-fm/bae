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
        // One button named by the artist, the full heading and the pinned
        // strip alike.
        .accessibilityElement(children: .ignore)
        .accessibilityLabel(Text(verbatim: name))
        .accessibilityAddTraits(.isButton)
        .accessibilityAction(.default, open)
        // The covers start `ThemeSpace.edge` closer than the grid's row gap.
        // The padding is outside the button, whose frame keeps the whole
        // picture.
        .padding(.bottom, pinned ? 0 : -ThemeSpace.edge)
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
            Text(verbatim: name)
                .themeText(.rowTitle)
                .lineLimit(1)
        }
        .padding(.horizontal, ThemeSpace.compact)
        .frame(maxWidth: .infinity, alignment: .leading)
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
    }
}

extension AlbumGridSlotContent {
    /// The heading of the artist's group `section` among the rows; `open`
    /// opens the artist.
    @MainActor
    static func heading(
        _ section: BridgeLibraryBrowseSection,
        open: @escaping () -> Void
    ) -> AlbumGridSlotContent {
        AlbumGridSlotContent(shows: .init(heading: section)) {
            AnyView(
                MacArtistGroupHeading(
                    name: section.title,
                    picture: section.image,
                    open: open
                )
                .frame(maxWidth: .infinity, alignment: .leading)
            )
        }
    }

    /// The pinned strip of the artist's group `section`; `open` opens the
    /// artist.
    @MainActor
    static func pinnedStrip(
        _ section: BridgeLibraryBrowseSection,
        open: @escaping () -> Void
    ) -> AlbumGridSlotContent {
        AlbumGridSlotContent(shows: .init(heading: section)) {
            AnyView(
                MacArtistGroupHeading(
                    name: section.title,
                    picture: section.image,
                    pinned: true,
                    open: open
                )
                // The scroll view reaches up over the library heading's last
                // points, above the strip, where the covers would show
                // through.
                .background(alignment: .top) {
                    Rectangle()
                        .fill(Theme.background)
                        .frame(height: albumGridRingReach)
                        .offset(y: -albumGridRingReach)
                }
            )
        }
    }
}
