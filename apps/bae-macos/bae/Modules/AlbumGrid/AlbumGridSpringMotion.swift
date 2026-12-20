import AppKit
import MacComponents
import SwiftUI

/// A change of the grid's rows that Core Animation plays: a detail opening,
/// growing, closing or switching, the window's width crossing a column count,
/// or the side pane's toggle. The pass that starts it lays the grid out where
/// the change ends and adds to each layer that moves an additive spring from
/// where the layer stood. The grid keeps the record until the springs end.
struct AlbumGridSpringMotion {
    /// Tells this motion's animations apart from every other motion's.
    let id: Int
    /// The spring every animation of the motion runs on.
    let spring: Spring
    /// The time the springs begin, in the media time. The side pane's
    /// toggle learns it when Core Animation commits the springs.
    let begin: SpringBegin
    /// The rows as they stood when the change began, which place a slot the
    /// grid builds while the motion runs.
    let old: AlbumGridPendingMotion
    /// How far the change moved the scroll offset, which a place in the old
    /// rows moves by to stand where the screen showed it.
    let scrolled: CGFloat
    /// The slots that stood in view when the change began and that the new
    /// rows put out of the span the grid builds, or no longer hold: each
    /// stays until the motion ends, so that it leaves the view on the
    /// spring.
    var leaving: Set<AlbumGridCell.Identity>

    /// The key of this motion's animation of `keyPath`.
    func key(_ keyPath: String) -> String {
        "grid motion \(id) \(keyPath)"
    }

    /// Where `slot` stood in the old rows, in the document as the change
    /// left it; nil when the old rows held no such slot.
    func place(of slot: AlbumGridRows.Slot) throws(AlbumGridRowsMiss) -> CGRect?
    {
        try old.place(of: slot).map { $0.offsetBy(dx: 0, dy: scrolled) }
    }
}

/// The geometry of a layer a motion moves, as its model gives it.
struct AlbumGridLayerPlace {
    let layer: CALayer
    let position: CGPoint
    let size: CGSize
    let opacity: Float

    init(_ layer: CALayer) {
        self.layer = layer
        position = layer.position
        size = layer.bounds.size
        opacity = layer.opacity
    }

    /// The springs that move `layer` from this place to where its model
    /// stands now.
    func moves(to now: AlbumGridLayerPlace) -> [AlbumGridLayerMove] {
        [
            AlbumGridLayerMove(
                layer: layer,
                keyPath: "position",
                offset: .point(
                    CGPoint(
                        x: position.x - now.position.x,
                        y: position.y - now.position.y
                    )
                )
            ),
            AlbumGridLayerMove(
                layer: layer,
                keyPath: "bounds.size",
                offset: .size(
                    CGSize(
                        width: size.width - now.size.width,
                        height: size.height - now.size.height
                    )
                )
            ),
            AlbumGridLayerMove(
                layer: layer,
                keyPath: "opacity",
                offset: .number(CGFloat(opacity - now.opacity))
            ),
        ]
        .filter { !$0.offset.isNone }
    }
}

/// One spring a motion adds to a layer.
struct AlbumGridLayerMove {
    let layer: CALayer
    let keyPath: String
    let offset: AdditiveOffset
}

/// The old rows' layout gives a slot a place that the old rows hold no
/// frame for: the layout and its rows disagree.
struct AlbumGridRowsMiss: Error, CustomStringConvertible {
    let index: Int

    var description: String {
        "the old rows hold no slot \(index) of their layout"
    }
}

extension AlbumGridPendingMotion {
    /// Where `slot` stood in the document before the change: where the slot
    /// the grid had built stood, else where the old rows put it, off screen
    /// or not; nil when the old rows hold no such slot. Throws when the old
    /// layout places the slot and its rows hold no frame there.
    func place(of slot: AlbumGridRows.Slot) throws(AlbumGridRowsMiss) -> CGRect?
    {
        if let shown = shown[slot.id] { return shown }
        guard let rows, let layout, let metrics,
            let index = layout.index(showing: slot.cell),
            // The old rows hold the card at the place of its list position,
            // and only when the same album stood there.
            slot.cell.isDetail || layout[index].id == slot.id
        else { return nil }
        return try frame(
            ofSlot: index,
            of: rows,
            layout: layout,
            metrics: metrics
        )
    }

    /// Where the old `rows` put the slot at `index` of their `layout`, in
    /// the document before the change. Throws when the rows hold no frame
    /// there.
    func frame(
        ofSlot index: Int,
        of rows: AlbumGridRows,
        layout: AlbumGridLayout,
        metrics: AlbumGridMetrics
    ) throws(AlbumGridRowsMiss) -> CGRect {
        guard
            let frame = rows.frame(
                ofSlot: index,
                spansRow: layout[index].spansRow
            )
        else { throw AlbumGridRowsMiss(index: index) }
        return metrics.documentFrame(frame)
    }
}
