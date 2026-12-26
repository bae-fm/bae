import BaeKit
import SwiftUI

/// Where the title bar's search field is, measured from the window's
/// trailing edge, so that a change of the window's width leaves it as it is:
/// the dropdown hangs under the field and reads no width of the window. The
/// field's width, which can follow the window's, is not part of its place.
struct SearchFieldPlace: Equatable {
    /// The field's end, from the window's trailing edge.
    let trailingInset: CGFloat
    /// The field's top in the bar.
    let top: CGFloat
    /// The field's height.
    let height: CGFloat

    /// The dropdown card's top: its gap under the title bar's bottom.
    var cardTop: CGFloat {
        top + height / 2 + MacTitleBar.height / 2 + ThemeSpace.inline
    }

    /// The region of the field, `width` wide, as the card sees it, from the
    /// card's top and trailing edge: the card hangs at `cardTop` with its
    /// trailing edge on the field's, so the field is above it.
    func fieldFromCard(width: CGFloat) -> TrailingRegion {
        TrailingRegion(
            trailingInset: 0,
            top: top - cardTop,
            width: width,
            height: height
        )
    }
}
