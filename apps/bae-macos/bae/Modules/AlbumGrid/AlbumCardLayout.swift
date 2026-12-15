import BaeKit
import CoreGraphics
import MacComponents

/// Where each part of an album card stands, in the card's own points, at one
/// width: the square cover inside the card's padding, and under it the
/// title, the artist line when the card shows one, and the year, each one
/// line of its text role, with the stack's spacing between them.
@MainActor
struct AlbumCardLayout {
    let width: CGFloat
    let cover: CGRect
    let title: CGRect
    /// The artist line's, nil for a card that shows none.
    let artistLine: CGRect?
    let year: CGRect
    /// The whole card: its padding around the cover and the lines.
    let height: CGFloat

    /// The padding around a card's cover and lines.
    nonisolated static let padding = ThemeSpace.compact

    init(width: CGFloat, showsArtistLine: Bool) {
        self.width = width
        let side = albumCoverSide(cardWidth: width)
        let padding = Self.padding
        cover = CGRect(x: padding, y: padding, width: side, height: side)
        var top = cover.maxY + ThemeSpace.compact + ThemeSpace.line
        func line(_ role: ThemeText) -> CGRect {
            let frame = CGRect(
                x: padding,
                y: top,
                width: side,
                height: role.macOSLineBox.height
            )
            top = frame.maxY + ThemeSpace.line
            return frame
        }
        title = line(.rowTitle)
        artistLine = showsArtistLine ? line(.detail) : nil
        year = line(.detail)
        height = year.maxY + padding
    }

    /// The lines' area: as wide as the cover, from the title's top to the
    /// year's bottom.
    var text: CGRect {
        CGRect(
            x: cover.minX,
            y: title.minY,
            width: cover.width,
            height: year.maxY - title.minY
        )
    }

    /// The page-coloured backing under the open card's ring.
    var ringBacking: CGRect {
        cover.insetBy(dx: -Artwork.ringGap, dy: -Artwork.ringGap)
    }

    /// The ring's outer edge: the ring stands outside the gap.
    var ring: CGRect {
        let outset = Artwork.ringGap + Artwork.ringWidth
        return cover.insetBy(dx: -outset, dy: -outset)
    }

    /// How far the card's height passes its width, which every card of the
    /// grid shares: the rows add it to the width of their cards.
    static func textHeight(showsArtistLine: Bool) -> CGFloat {
        // The narrowest card whose cover's side follows its width.
        let layout = AlbumCardLayout(
            width: 2 * padding,
            showsArtistLine: showsArtistLine
        )
        return layout.height - layout.width
    }
}

/// The side of the cover of a card `cardWidth` wide.
func albumCoverSide(cardWidth: CGFloat) -> CGFloat {
    max(0, cardWidth - 2 * AlbumCardLayout.padding)
}
