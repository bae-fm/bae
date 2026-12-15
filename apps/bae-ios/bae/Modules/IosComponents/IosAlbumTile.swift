import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// An album's tile: one button that opens the album, its cover over its
/// title and line. `unplayable`: only another device holds the album's files,
/// so its cover and words show dimmed; the tile still opens the album.
public struct IosAlbumTile: View {
    @CountsBody(IosAlbumTile.self)
    private var countsBody

    private let title: String
    private let line: String
    private let cover: ImageContent?
    private let isUnplayable: Bool
    private let action: () -> Void

    public init(
        title: String,
        line: String,
        cover: ImageContent?,
        unplayable: Bool = false,
        action: @escaping () -> Void
    ) {
        self.title = title
        self.line = line
        self.cover = cover
        self.isUnplayable = unplayable
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            VStack(alignment: .leading, spacing: 0) {
                Artwork(cover, cornerRadius: ThemeRadius.cover, dimmed: isUnplayable)
                    .padding(.bottom, ThemeSpace.compact)
                VStack(alignment: .leading, spacing: 0) {
                    // Each line takes the role, so each is the board's line
                    // high: the role's spare height goes around the Text it
                    // sets, not once around the pair.
                    Text(verbatim: title)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textPrimary)
                    Text(verbatim: line)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
                .lineLimit(1)
                .opacity(isUnplayable ? ThemeOpacity.dimmed : 1)
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text(verbatim: "\(title), \(line)"))
        .countsLayout(countsBody)
    }
}

/// A tile's place while the grid has not read its album yet: the cover's
/// plain tile, with no words.
public struct IosAlbumTilePlaceholder: View {

    public init() {}
    @CountsBody(IosAlbumTilePlaceholder.self)
    private var countsBody

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            Rectangle()
                .fill(Theme.missingArt)
                .aspectRatio(1, contentMode: .fit)
                .clipShape(.rect(cornerRadius: ThemeRadius.cover))
                .padding(.bottom, ThemeSpace.compact)
            Text(verbatim: " ").themeText(.detail)
            Text(verbatim: " ").themeText(.detail)
        }
        .accessibilityHidden(true)
        .countsLayout(countsBody)
    }
}
