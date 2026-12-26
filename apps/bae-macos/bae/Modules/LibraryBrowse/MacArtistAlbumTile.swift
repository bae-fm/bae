import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// One album card in an artist's detail-pane grid: cover over title and year.
/// When only another device holds the album's files, the cover and words
/// show dimmed, and the card still opens the album.
struct MacArtistAlbumTile: View {
    @CountsBody(MacArtistAlbumTile.self)
    private var countsBody

    let entry: BridgeAlbumAppearance
    /// The side the cover is decoded at: at least the side the tile draws
    /// it, so the cover is only ever scaled down.
    let coverDecodeSide: CGFloat
    let onTap: () -> Void

    private var album: BridgeAlbum { entry.album }

    /// What a tile takes under its square cover: two gaps, the title's line
    /// and the detail's line.
    static var heightUnderCover: CGFloat {
        2 * ThemeSpace.compact + ThemeText.rowTitle.macOSLineBox.height
            + ThemeText.detail.macOSLineBox.height
    }

    /// The year, after the artists when core gives the tile an artist line.
    static func detailLine(
        of entry: BridgeAlbumAppearance,
        locale: Locale = .autoupdatingCurrent
    ) -> String? {
        let year = entry.album.year.map {
            PressingText.year($0, locale: locale)
        }
        guard let line = entry.displayArtistLine else {
            return year
        }
        return [line.text, year].compactMap { $0 }.commaJoined(locale: locale)
    }

    var body: some View {
        Button(action: onTap) {
            VStack(alignment: .leading, spacing: ThemeSpace.compact) {
                Artwork(
                    imageRef: album.cover,
                    pointSize: coverDecodeSide,
                    cornerRadius: nil,
                    dimmed: entry.primaryReleaseUnplayable
                )
                .aspectRatio(1, contentMode: .fit)
                .clipShape(
                    RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                )
                Text(album.title)
                    .themeText(.rowTitle)
                    .foregroundStyle(.primary)
                    .lineLimit(1)
                    .unplayableAlbumText(
                        entry.primaryReleaseUnplayable,
                        names: true
                    )
                StableOptionalText(
                    text: Self.detailLine(of: entry),
                    role: .detail,
                    foreground: .secondary,
                    lineLimit: 1
                )
                .unplayableAlbumText(entry.primaryReleaseUnplayable)
            }
        }
        .buttonStyle(.accentPlain)
        .countsLayout(countsBody)
    }
}
