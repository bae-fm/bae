import BaeKit
import SwiftUI

/// An artist's heading across the grouped grid: the artist's round picture,
/// name and album count, which opens the artist. The grid pins it under the
/// bar, on the screen's colour, while that artist's albums scroll.
struct IosArtistGroupHeading: View {
    private let name: String
    private let count: String
    private let picture: ImageContent?
    private let action: () -> Void

    init(
        name: String,
        count: String,
        picture: ImageContent?,
        action: @escaping () -> Void
    ) {
        self.name = name
        self.count = count
        self.picture = picture
        self.action = action
    }

    var body: some View {
        Button(action: action) {
            HStack(spacing: ThemeSpace.group) {
                Artwork(picture, round: true)
                    .frame(width: ThemeSize.rowArtwork, height: ThemeSize.rowArtwork)
                VStack(alignment: .leading, spacing: 0) {
                    Text(verbatim: name)
                        .themeText(.heading)
                        .foregroundStyle(Theme.textPrimary)
                    Text(verbatim: count)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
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
}
