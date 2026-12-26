import BaeKit
import SwiftUI

/// What the title bar measures of itself, which gives the search field's
/// place. The bar writes each measurement, and the views that show something
/// of one read it, so a new measurement redraws those views alone.
///
/// The field's width follows the window's where the bar is short of room, so
/// no view observes the width: a resize runs no view's body for it.
@MainActor
@Observable
final class TitleBarMeasurements {
    /// The field's top and bottom in the bar, nil until the bar shows.
    private var searchFieldSpan: ClosedRange<CGFloat>?
    /// The field's width, which a reader takes at the moment it needs it.
    @ObservationIgnored
    private(set) var searchFieldWidth: CGFloat = 0
    /// The width of the activity and avatar buttons, which end the bar.
    private(set) var trailingWidth: CGFloat = 0
    /// The padding at the bar's trailing end, nil until the bar shows.
    private var trailingPadding: CGFloat?

    /// Where the search field is: the buttons, the gap and the bar's padding
    /// end the bar after it. Nil until the bar has measured the field and the
    /// buttons.
    var searchFieldPlace: SearchFieldPlace? {
        guard let trailingPadding, trailingWidth > 0, let searchFieldSpan
        else { return nil }
        return SearchFieldPlace(
            trailingInset: trailingPadding + trailingWidth + ThemeSpace.group,
            top: searchFieldSpan.lowerBound,
            height: searchFieldSpan.upperBound - searchFieldSpan.lowerBound
        )
    }

    func measureSearchField(span: ClosedRange<CGFloat>) {
        searchFieldSpan = span
    }

    func measureSearchField(width: CGFloat) {
        searchFieldWidth = width
    }

    func measureTrailingButtons(width: CGFloat) {
        trailingWidth = width
    }

    func measureTrailingPadding(_ padding: CGFloat) {
        trailingPadding = padding
    }
}
