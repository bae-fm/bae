import CoreGraphics
import MacComponents
import SwiftUI

/// The places an animated change of the grid moves its slots between.
enum AlbumGridMotion {
    /// What starts an animated change, which says the spring that runs it.
    enum Kind {
        /// A change that runs on the grid's own spring: a detail opening,
        /// growing, closing or switching, or the window's width crossing a
        /// column count.
        case own
        /// The side pane opening or closing, which runs on the pane's spring
        /// and begins when the pane's motion says.
        case pane(SidePaneMotion)

        static let detailSpring = Spring(response: 0.3, dampingRatio: 0.85)

        var spring: Spring {
            switch self {
            case .own: Self.detailSpring
            case .pane: QueuePanelMotion.spring
            }
        }
    }

    /// Where the slot `id`, which stood at `before` and which the new rows
    /// put at `to`, starts a motion, and how opaque it is then: a slot moves
    /// from where it stood, and a detail that the old rows held closed, or
    /// did not hold, opens from the height 0 at the top it ends at, fading
    /// in when it is new. Nil for a slot that stands where the new rows put
    /// it, such as an album that is new to the list.
    static func start(
        of id: AlbumGridCell.Identity,
        before: CGRect?,
        to: CGRect
    ) -> (frame: CGRect, opacity: CGFloat)? {
        guard id.isDetail else { return before.map { ($0, 1) } }
        guard let before, before.height >= 1 else {
            return (collapsed(to), before == nil ? 0 : 1)
        }
        return (before, 1)
    }

    static func collapsed(_ frame: CGRect) -> CGRect {
        CGRect(x: frame.minX, y: frame.minY, width: frame.width, height: 0)
    }
}

/// An animated change that has begun, and has not yet reached the grid's
/// rows: the rows and slots as they stood.
struct AlbumGridPendingMotion {
    let kind: AlbumGridMotion.Kind
    let rows: AlbumGridRows?
    let layout: AlbumGridLayout?
    let metrics: AlbumGridMetrics?
    /// The scroll offset, and the part of the document the scroll view
    /// showed.
    let offset: CGFloat
    let shownSpan: ClosedRange<CGFloat>
    /// The frame of each slot in the document.
    let shown: [AlbumGridCell.Identity: CGRect]
    /// The change that began the animated change has reached the rows.
    var armed = false
}

/// Where the grid places the library's heading above it in one pass: how far
/// the heading has collapsed, 0 at its full size and 1 collapsed, and the
/// space left of the library's capped column, which lines the heading's left
/// edge up with the first column of cards.
struct AlbumGridHeadingPlace: Equatable {
    let collapse: CGFloat
    let inset: CGFloat
}
