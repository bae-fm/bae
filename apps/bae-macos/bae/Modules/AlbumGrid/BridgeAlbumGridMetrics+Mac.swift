import BaeKit
import CoreGraphics

extension BridgeAlbumGridMetrics {
    /// The space left of the library's capped column, which centres it.
    public var leadingInset: CGFloat {
        rowLeft - LibraryContentContainer.horizontalPadding
    }

    /// The height the list counts a row of cards as when it sizes its
    /// window: a card's cover and the gap under it, which is shorter than
    /// the card.
    var rowHeight: CGFloat {
        cardWidth + ThemeSpace.page
    }

    /// The side of each card's cover.
    var coverSide: CGFloat { albumCoverSide(cardWidth: cardWidth) }
}
