import BaeKit
import SwiftUI

/// What the title bar measures of itself, which gives the search field's
/// place. The bar writes each measurement, and the views that show something
/// of one read it, so a new measurement redraws those views alone.
///
/// The field's width follows the window's where the bar is short of room, so
/// no view observes its points (`SearchFieldWidth`): a resize runs no view's
/// body for them.
@MainActor
@Observable
final class TitleBarMeasurements {
    /// The search field as the bar measured it, nil until the bar shows.
    private var searchField: MeasuredSearchField?
    /// The width of the activity and avatar buttons, which end the bar.
    private(set) var trailingWidth: CGFloat = 0
    /// The padding at the bar's trailing end, nil until the bar shows.
    private var trailingPadding: CGFloat?

    /// Where the search field is: the buttons, the gap and the bar's padding
    /// end the bar after it. Nil until the bar has measured the field and the
    /// buttons.
    var searchFieldPlace: SearchFieldPlace? {
        guard let trailingPadding, trailingWidth > 0, let searchField
        else { return nil }
        let span = searchField.span
        return SearchFieldPlace(
            trailingInset: trailingPadding + trailingWidth + ThemeSpace.group,
            top: span.lowerBound,
            height: span.upperBound - span.lowerBound,
            width: searchField.width
        )
    }

    /// Take the field's frame in the bar. A new width changes no observed
    /// value, and the span is written only when it changed.
    func measureSearchField(frame: CGRect) {
        let span = frame.minY...frame.maxY
        guard let measured = searchField else {
            searchField = MeasuredSearchField(
                span: span,
                width: SearchFieldWidth(points: frame.width)
            )
            return
        }
        measured.width.points = frame.width
        if measured.span != span { searchField?.span = span }
    }

    func measureTrailingButtons(width: CGFloat) {
        trailingWidth = width
    }

    func measureTrailingPadding(_ padding: CGFloat) {
        trailingPadding = padding
    }

    /// The search field's top and bottom in the bar, and its width.
    private struct MeasuredSearchField {
        var span: ClosedRange<CGFloat>
        let width: SearchFieldWidth
    }
}
