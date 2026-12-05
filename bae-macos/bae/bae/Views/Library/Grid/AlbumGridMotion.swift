import CoreGraphics
import SwiftUI

/// An animated change of the grid's rows: where each slot stood when the
/// change began, and the spring that moves the slots to the places the new
/// rows give them.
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

    let kind: Kind
    let track: SpringTrack
    /// Each slot's frame in the document when the change began.
    let from: [AlbumGridCell.Identity: CGRect]
    /// How far the rows stood lifted when the change began.
    let fromShift: CGFloat
    /// Where the heading stood when the change began.
    let fromHeading: AlbumGridHeadingPlace
    /// The farthest any slot moves, in points, which carries the speed of
    /// this motion into the one that replaces it.
    let distance: CGFloat

    /// This motion with its spring begun at `time`: the same places and the
    /// same speed, a frame later.
    func begun(at time: CFTimeInterval) -> AlbumGridMotion {
        AlbumGridMotion(
            kind: kind,
            track: track.restarted(at: time),
            from: from,
            fromShift: fromShift,
            fromHeading: fromHeading,
            distance: distance
        )
    }

    /// How far the slots have come from where they stood to where the rows
    /// put them, 0 to 1 and beyond while the spring overshoots.
    func reached(at time: CFTimeInterval) -> CGFloat {
        CGFloat(track.reached(at: time))
    }

    func isSettled(at time: CFTimeInterval) -> Bool {
        track.isSettled(at: time)
    }

    /// The speed of the motion at `time`, in points per second.
    func pointsPerSecond(at time: CFTimeInterval) -> CGFloat {
        CGFloat(track.speed(at: time)) * distance
    }

    /// Where a slot that the rows put at `to` stands once the motion has
    /// `reached` that share of its way, and how opaque it is: a slot moves
    /// from where the old rows put it, and the detail that the old rows did
    /// not hold opens from the height 0 and fades in. A slot that the old
    /// rows did not hold at all, such as an album that is new to the list,
    /// stands where the new rows put it.
    func frame(
        of id: AlbumGridCell.Identity,
        at to: CGRect,
        reached: CGFloat
    ) -> (frame: CGRect, opacity: CGFloat) {
        if let before = from[id] {
            // A detail that opens from no height keeps the top it ends at.
            if id.isDetail, before.height < 1 {
                return (Self.between(Self.collapsed(to), to, reached), 1)
            }
            return (Self.between(before, to, reached), 1)
        }
        if id.isDetail {
            let fade = min(max(reached, 0), 1)
            return (Self.between(Self.collapsed(to), to, reached), fade)
        }
        return (to, 1)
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
    /// How far an earlier animated change had lifted the rows.
    let shift: CGFloat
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
