import BaeKit
import SwiftUI

private let albumCardSize: CGFloat = 200
private let gridSpacing = ThemeSpace.page

/// The grid's columns at one available width.
public struct AlbumGridMetrics {
    /// The width a row spans: every column and the gaps between them.
    let rowWidth: CGFloat
    let columnCount: Int
    let cardWidth: CGFloat
    /// The space left of the library's capped column, which centres it.
    public let leadingInset: CGFloat

    public init(width: CGFloat, fullWidth: Bool) {
        let column =
            fullWidth ? width : min(width, LibraryContentContainer.maxWidth)
        leadingInset = max(0, (width - column) / 2)
        rowWidth = max(
            0,
            column - LibraryContentContainer.horizontalPadding * 2
        )
        columnCount = max(
            1,
            Int(floor((rowWidth + gridSpacing) / (albumCardSize + gridSpacing)))
        )
        cardWidth = max(
            0,
            (rowWidth - CGFloat(columnCount - 1) * gridSpacing)
                / CGFloat(columnCount)
        )
    }

    /// The height the list counts a row of cards as when it sizes its
    /// window: a card's cover and the gap under it, which is shorter than
    /// the card.
    var rowHeight: CGFloat {
        cardWidth + gridSpacing
    }

    /// The gap between columns, and between rows.
    static var spacing: CGFloat { gridSpacing }

    /// The side of each card's cover.
    var coverSide: CGFloat { albumCoverSide(cardWidth: cardWidth) }
}
