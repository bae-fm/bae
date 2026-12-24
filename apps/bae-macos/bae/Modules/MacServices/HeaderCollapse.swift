import CoreGraphics
import Foundation

/// How far the library's heading collapses over scrolling content, 0 fully
/// expanded and 1 fully compact: within the first `trackDistance` points of
/// the content's top it tracks the offset 1:1, so the heading scrubs closed
/// with the first points of scroll and reopens only as the content returns to
/// the very top; past that distance it is compact. The album grid collapses
/// its heading by its own offset, and the heading over the other pages by the
/// offset of the scroll view it follows (`LibraryPageScrolls`).
public enum HeaderCollapse {
    /// Scroll distance over which the heading scrubs between its end states
    /// at the top of the content.
    public static let trackDistance: Double = 64

    /// How far the heading collapses with the content scrolled `offset`
    /// points from its top.
    public static func progress(atOffset offset: Double) -> Double {
        min(max(offset / trackDistance, 0), 1)
    }

    /// A measure of the heading at `collapse`, in a straight line from
    /// `full` at 0 to `collapsed` at 1.
    public static func between(
        _ full: CGFloat,
        _ collapsed: CGFloat,
        at collapse: CGFloat
    ) -> CGFloat {
        full + (collapsed - full) * collapse
    }
}
