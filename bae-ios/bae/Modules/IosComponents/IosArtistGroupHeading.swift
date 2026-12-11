import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// An artist's heading across the grouped grid: the artist's round picture
/// and name, which opens the artist. While that artist's albums
/// scroll under the bar, the grid pins it (`pinned`) as a slim strip of the
/// picture and name on the screen's colour. The item keeps the
/// full heading's height either way, so the albums under it don't move as it
/// pins; the space below the strip is empty, and touches there reach the
/// albums beneath.
public struct IosArtistGroupHeading: View {
    @CountsBody(IosArtistGroupHeading.self)
    private var countsBody

    private let name: String
    private let picture: ImageContent?
    private let pinned: Bool
    private let action: () -> Void

    public init(
        name: String,
        picture: ImageContent?,
        pinned: Bool,
        action: @escaping () -> Void
    ) {
        self.name = name
        self.picture = picture
        self.pinned = pinned
        self.action = action
    }

    /// The pinned strip's picture.
    private static let pinnedPicture: CGFloat = 32

    public var body: some View {
        ZStack(alignment: .top) {
            full
                // Pinned, the full heading only holds the item's height:
                // unseen, untouchable and unread.
                .opacity(pinned ? 0 : 1)
                .allowsHitTesting(!pinned)
                .accessibilityHidden(pinned)
            if pinned {
                strip
            }
        }
        .countsLayout(countsBody)
    }

    private var full: some View {
        Button(action: action) {
            HStack(spacing: ThemeSpace.group) {
                Artwork(picture, round: true)
                    .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
                nameText
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.vertical, ThemeSpace.related)
            .background(Theme.background)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }

    private var strip: some View {
        Button(action: action) {
            HStack(spacing: ThemeSpace.group) {
                Artwork(picture, round: true)
                    .frame(width: Self.pinnedPicture, height: Self.pinnedPicture)
                nameText
                    .lineLimit(1)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.vertical, ThemeSpace.related)
            .background(Theme.background)
            .overlay(alignment: .bottom) {
                Rectangle()
                    .fill(Theme.hairline)
                    .frame(height: ThemeSpace.hairline)
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityElement(children: .combine)
        .accessibilityAddTraits(.isHeader)
    }

    private var nameText: some View {
        Text(verbatim: name)
            .themeText(.heading)
            .foregroundStyle(Theme.textPrimary)
    }
}
