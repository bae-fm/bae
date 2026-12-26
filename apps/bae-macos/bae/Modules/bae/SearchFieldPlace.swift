import BaeKit
import SwiftUI

/// Where the title bar's search field is, measured from the window's
/// trailing edge, so that a change of the window's width leaves it as it is:
/// the dropdown hangs under the field and reads no width of the window. The
/// field's width can follow the window's, so the place has the object that
/// keeps its points, and a new width leaves the place equal to itself.
struct SearchFieldPlace: Equatable {
    /// The field's end, from the window's trailing edge.
    let trailingInset: CGFloat
    /// The field's top in the bar.
    let top: CGFloat
    /// The field's height.
    let height: CGFloat
    /// The field's width.
    let width: SearchFieldWidth

    /// The dropdown card's top: its gap under the title bar's bottom.
    var cardTop: CGFloat {
        top + height / 2 + MacTitleBar.height / 2 + ThemeSpace.inline
    }

    /// The region of the field, as wide as it is now, as the card sees it,
    /// from the card's top and trailing edge: the card hangs at `cardTop`
    /// with its trailing edge on the field's, so the field is above it.
    @MainActor
    var fieldFromCard: TrailingRegion {
        TrailingRegion(
            top: top - cardTop,
            width: width.points,
            height: height
        )
    }
}

/// The search field's width, which a reader takes at the moment it needs it.
/// No view observes it, and it is equal only to itself, so a resize that
/// changes the points runs no view's body.
@MainActor
final class SearchFieldWidth: Equatable {
    var points: CGFloat

    init(points: CGFloat) {
        self.points = points
    }

    nonisolated static func == (lhs: SearchFieldWidth, rhs: SearchFieldWidth)
        -> Bool
    {
        lhs === rhs
    }
}
