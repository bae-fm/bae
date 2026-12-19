import AppKit
import BaeKit
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// A release group's header on the pressing table's grid: its cover, then its
/// title over its artist where the label column starts, and a rule under
/// them.
struct MacReleaseCard: View {
    @CountsBody(MacReleaseCard.self)
    private var countsBody

    private static let coverSize: CGFloat = 40

    let group: ReleaseGroup

    var body: some View {
        Group {
            Artwork(
                content: group.coverImageContent,
                pointSize: Self.coverSize,
                cornerRadius: nil
            )
            .frame(width: Self.coverSize, height: Self.coverSize)
            .clipShape(RoundedRectangle(cornerRadius: ThemeRadius.artwork))
            .layoutPiece(PressingPiece.cover)
            titles
                .layoutPiece(PressingPiece.cardTitles)
            MacHairline()
                .padding(.horizontal, ThemeSpace.related)
                .padding(.bottom, ThemeSpace.line)
                .layoutPiece(PressingPiece.cardRule)
        }
        .countsLayout(countsBody)
    }

    private var titles: some View {
        VStack(alignment: .leading, spacing: 0) {
            Text(group.title)
                .themeText(.strong)
                .cutLine(.prose)
            if let artist = group.artist {
                Text(artist)
                    .themeText(.body)
                    .foregroundStyle(Theme.textSecondary)
                    .cutLine(.prose)
            }
            ForEach(Array(group.sources.enumerated()), id: \.offset) {
                _,
                source in
                if source.albumLinksUnread {
                    let name = bridgeCatalogName(catalog: source.source)
                    Text(
                        "Could not read this album’s links on \(name); it may also be listed separately."
                    )
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                }
            }
        }
        // The titles take the card's width, as a short title does too.
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

/// One source's name, opening its editorial page for the album. A source that
/// returned the release ungrouped has no page, so its name is text.
struct AlbumSourceLink: View {
    @CountsBody(AlbumSourceLink.self)
    private var countsBody

    let source: BridgeReleaseGroupSource

    var body: some View {
        Group {
            let name = bridgeCatalogName(catalog: source.source)
            if let url = source.groupUrl {
                Button {
                    NSWorkspace.shared.open(url)
                } label: {
                    HStack(spacing: ThemeSpace.inline) {
                        Text(name)
                        Image(systemName: "arrow.up.right")
                            .themeIcon(.small)
                            .foregroundStyle(Theme.textTertiary)
                    }
                    .themeText(.chip)
                    .foregroundStyle(Theme.textSecondary)
                }
                .buttonStyle(.accentPlain)
                .help(String(localized: "Open this album on \(name)"))
            }
            else {
                Text(name)
                    .themeText(.chip)
                    .foregroundStyle(Theme.textSecondary)
            }
        }
        .countsLayout(countsBody)
    }
}
