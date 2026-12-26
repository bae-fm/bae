import BaeKit
import SwiftUI

/// What the title bar measures of itself, which gives the search field's
/// place. The bar writes each measurement, and the views that show something
/// of one read it, so a new measurement redraws those views alone.
@MainActor
@Observable
final class TitleBarMeasurements {
    /// The field's top and size in the bar. Its left is zero, so that a
    /// change of the window's width does not change it.
    private var searchFieldBox: CGRect = .zero
    /// The width of the activity and avatar buttons, which end the bar.
    private(set) var trailingWidth: CGFloat = 0
    /// The padding at the bar's trailing end, nil until the bar shows.
    private var trailingPadding: CGFloat?

    /// Where the search field is: the buttons, the gap and the bar's padding
    /// end the bar after it. Nil until the bar has measured the field and the
    /// buttons.
    var searchFieldPlace: SearchFieldPlace? {
        guard let trailingPadding, trailingWidth > 0, searchFieldBox.height > 0
        else { return nil }
        return SearchFieldPlace(
            field: TrailingRegion(
                trailingInset: trailingPadding + trailingWidth
                    + ThemeSpace.group,
                top: searchFieldBox.minY,
                width: searchFieldBox.width,
                height: searchFieldBox.height
            )
        )
    }

    func measureSearchField(_ box: CGRect) {
        searchFieldBox = box
    }

    func measureTrailingButtons(width: CGFloat) {
        trailingWidth = width
    }

    func measureTrailingPadding(_ padding: CGFloat) {
        trailingPadding = padding
    }
}
