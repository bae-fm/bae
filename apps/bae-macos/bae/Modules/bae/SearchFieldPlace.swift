import BaeKit
import SwiftUI

/// Where the title bar's search field is, measured from the window's
/// trailing edge, so that a change of the window's width leaves it as it is:
/// the dropdown hangs under the field and reads no width of the window.
struct SearchFieldPlace: Equatable {
    /// The field's region in the bar.
    let field: TrailingRegion

    /// The dropdown card's top: its gap under the title bar's bottom.
    var cardTop: CGFloat {
        field.top + field.height / 2 + MacTitleBar.height / 2
            + ThemeSpace.inline
    }

    /// The field's region as the card sees it, from the card's top and
    /// trailing edge: the card hangs at `cardTop` with its trailing edge on
    /// the field's, so the field is above it.
    var fieldFromCard: TrailingRegion {
        TrailingRegion(
            trailingInset: 0,
            top: field.top - cardTop,
            width: field.width,
            height: field.height
        )
    }
}
