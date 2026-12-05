import Foundation
import Observation

/// Collapse state for a screen header that yields its vertical room to the
/// scrolling content beneath it.
///
/// `progress` (0 = fully expanded, 1 = fully compact) is a pure function of
/// the scroll position of whichever pane reported last: within the first
/// `trackDistance` points it tracks the offset 1:1, so the header scrubs
/// closed with the first points of scroll and reopens only as the content
/// returns to the very top; past that distance it is simply compact. Nothing
/// changes it once the scroll rests.
///
/// Multiple panes may report (a split view's list and detail); the model
/// follows the most recent reporter, so the header always reflects the pane
/// the user is actually scrolling.
@Observable
@MainActor
final class HeaderCollapse {
    /// 0 = fully expanded, 1 = fully compact.
    private(set) var progress: Double = 0

    /// Scroll distance over which the header scrubs between its end states
    /// at the top of the content.
    nonisolated static let trackDistance: Double = 64

    /// Report a pane's scroll position. `offset` is the content offset from
    /// the top edge (0 = at rest at the top), normalized for content insets
    /// and clamped to the scrollable span by the reporter.
    func reportScroll(offset: Double) {
        progress = Self.progress(atOffset: offset)
    }

    /// How far the header collapses with the content scrolled `offset`
    /// points from its top.
    nonisolated static func progress(atOffset offset: Double) -> Double {
        min(max(offset / trackDistance, 0), 1)
    }
}
