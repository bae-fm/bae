import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import SwiftUI

/// One album card in an artist's detail-pane grid: cover over title and year.
/// When only another device holds the album's files, or the library lacks the
/// album, the cover and words show dimmed, and the card still opens the album.
struct MacArtistAlbumTile: View {
    @CountsBody(MacArtistAlbumTile.self)
    private var countsBody

    /// What a tile shows of an album, one the library holds or lacks.
    private struct Face {
        let cover: ImageContent?
        let title: String
        let detail: String?
        /// Why the cover and words show dimmed: the files are on another
        /// device only, or the library lacks the album.
        let unplayable: Bool
        let notInLibrary: Bool

        var dimmed: Bool { unplayable || notInLibrary }
    }

    private let face: Face
    /// The side the cover is decoded at: at least the side the tile draws
    /// it, so the cover is only ever scaled down.
    private let coverDecodeSide: CGFloat
    private let onTap: () -> Void

    /// A tile for an album the library holds.
    init(
        entry: BridgeAlbumAppearance,
        coverDecodeSide: CGFloat,
        onTap: @escaping () -> Void
    ) {
        face = Face(
            cover: entry.album.cover.map(ImageContent.libraryImage),
            title: entry.album.title,
            detail: Self.detailLine(of: entry),
            unplayable: entry.primaryReleaseUnplayable,
            notInLibrary: false
        )
        self.coverDecodeSide = coverDecodeSide
        self.onTap = onTap
    }

    /// A tile for an album a catalog lists that the library lacks. In a
    /// role's section (`credited`) its line names who the album is credited
    /// to.
    init(
        lacked item: BridgeLackedItem,
        credited: Bool,
        coverDecodeSide: CGFloat,
        onTap: @escaping () -> Void
    ) {
        face = Face(
            cover: item.coverUrl.map(ImageContent.catalogCover),
            title: item.title,
            detail: Self.detailLine(
                artists: credited ? item.credit : nil,
                year: item.year.map { Int32($0) }
            ),
            unplayable: false,
            notInLibrary: true
        )
        self.coverDecodeSide = coverDecodeSide
        self.onTap = onTap
    }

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
        detailLine(
            artists: entry.displayArtistLine?.text,
            year: entry.album.year,
            locale: locale
        )
    }

    private static func detailLine(
        artists: String?,
        year: Int32?,
        locale: Locale = .autoupdatingCurrent
    ) -> String? {
        let year = year.map { PressingText.year($0, locale: locale) }
        guard let artists else {
            return year
        }
        return [artists, year].compactMap { $0 }.commaJoined(locale: locale)
    }

    var body: some View {
        Button(action: onTap) {
            VStack(alignment: .leading, spacing: ThemeSpace.compact) {
                Artwork(
                    content: face.cover,
                    pointSize: coverDecodeSide,
                    cornerRadius: nil,
                    dimmed: face.dimmed
                )
                .aspectRatio(1, contentMode: .fit)
                .clipShape(
                    RoundedRectangle(cornerRadius: ThemeRadius.artwork)
                )
                Text(face.title)
                    .themeText(.rowTitle)
                    .foregroundStyle(.primary)
                    .lineLimit(1)
                    .unplayableAlbumText(face.unplayable, names: true)
                    .opacity(face.notInLibrary ? ThemeOpacity.dimmed : 1)
                StableOptionalText(
                    text: face.detail,
                    role: .detail,
                    foreground: .secondary,
                    lineLimit: 1
                )
                .unplayableAlbumText(face.unplayable)
                .opacity(face.notInLibrary ? ThemeOpacity.dimmed : 1)
            }
        }
        .buttonStyle(.accentPlain)
        .saysNotInLibrary(
            face.notInLibrary,
            after: [face.title, face.detail]
        )
        .countsLayout(countsBody)
    }
}
