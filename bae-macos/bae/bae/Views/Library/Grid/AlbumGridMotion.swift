import CoreGraphics
import SwiftUI

/// The side pane's motion of the grid's rows: where each slot stood when the
/// pane began to move, and the pane's spring, which moves the slots to the
/// places the new rows give them on every frame of the pane's motion. The
/// grid's own changes run on Core Animation (`AlbumGridSpringMotion`).
struct AlbumGridMotion {
    /// What starts an animated change, which says the spring that runs it.
    enum Kind {
        /// A change that runs on the grid's own spring: a detail opening,
        /// growing, closing or switching, or the window's width crossing a
        /// column count.
        case own
        /// The side pane opening or closing, which the window's clock moves.
        case pane

        static let detailSpring = Spring(response: 0.3, dampingRatio: 0.85)
    }

    let track: SpringTrack
    /// Each slot's frame in the document when the change began.
    let from: [AlbumGridCell.Identity: CGRect]
    /// How far the rows stood lifted when the change began.
    let fromShift: CGFloat
    /// Where the heading stood when the change began.
    let fromHeading: AlbumGridHeadingPlace

    /// How far the slots have come from where they stood to where the rows
    /// put them, 0 to 1 and beyond while the spring overshoots.
    func reached(at time: CFTimeInterval) -> CGFloat {
        CGFloat(track.reached(at: time))
    }

    /// Where a slot that the rows put at `to` stands once the motion has
    /// `reached` that share of its way, and how opaque it is, from where it
    /// starts (`start(of:before:to:)`).
    func frame(
        of id: AlbumGridCell.Identity,
        at to: CGRect,
        reached: CGFloat
    ) -> (frame: CGRect, opacity: CGFloat) {
        guard let start = Self.start(of: id, before: from[id], to: to) else {
            return (to, 1)
        }
        let fade = min(max(reached, 0), 1)
        return (
            Self.between(start.frame, to, reached),
            start.opacity + (1 - start.opacity) * fade
        )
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

    /// Where the heading stands once the motion has `reached` that share of
    /// its way from where it stood to `end`: on the cards' spring, so that it
    /// moves in the same frames as they do.
    func heading(to end: AlbumGridHeadingPlace, reached: CGFloat)
        -> AlbumGridHeadingPlace
    {
        AlbumGridHeadingPlace(
            collapse: fromHeading.collapse
                + (end.collapse - fromHeading.collapse) * reached,
            inset: fromHeading.inset + (end.inset - fromHeading.inset) * reached
        )
    }

    /// Where the detail that the rows no longer hold stands: closing to the
    /// height 0 where it stood, lifted with the rows above it, which the
    /// shift of the new rows moves, and fading out.
    func leavingFrame(of before: CGRect, reached: CGFloat, shift: CGFloat) -> (
        frame: CGRect, opacity: CGFloat
    ) {
        let end = Self.collapsed(before)
            .offsetBy(dx: 0, dy: fromShift - shift)
        return (
            Self.between(before, end, reached),
            1 - min(max(reached, 0), 1)
        )
    }

    static func collapsed(_ frame: CGRect) -> CGRect {
        CGRect(x: frame.minX, y: frame.minY, width: frame.width, height: 0)
    }

    static func between(_ from: CGRect, _ to: CGRect, _ reached: CGFloat)
        -> CGRect
    {
        CGRect(
            x: from.minX + (to.minX - from.minX) * reached,
            y: from.minY + (to.minY - from.minY) * reached,
            width: from.width + (to.width - from.width) * reached,
            height: max(0, from.height + (to.height - from.height) * reached)
        )
    }
}

/// An animated change that has begun, and has not yet reached the grid's
/// rows: the rows and slots as they stood.
struct AlbumGridPendingMotion {
    let kind: AlbumGridMotion.Kind
    let rows: AlbumGridRows?
    let layout: AlbumGridLayout?
    let metrics: AlbumGridMetrics?
    /// How far the side pane's motion had lifted the rows.
    let shift: CGFloat
    /// The scroll offset, and the part of the document the scroll view
    /// showed.
    let offset: CGFloat
    let shownSpan: ClosedRange<CGFloat>
    /// The frame of each slot in the document.
    let shown: [AlbumGridCell.Identity: CGRect]
    /// Where the heading stood.
    let heading: AlbumGridHeadingPlace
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
