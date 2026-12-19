import BaeKit
import MacComponents
import OSLog
import SwiftUI

/// An owner's drag of an entry in a playlist. The list's gesture calls `move`
/// at each move of the pointer: the floating copy follows it in AppKit, and
/// the observed value changes only when the drag begins or ends or its drop
/// gap moves to another place. Neither the pointer's position nor the rows'
/// places is observed.
@MainActor
@Observable
final class PlaylistReorderDrag {
    /// The entry being dragged, or nil while none is.
    private(set) var lifted: PlaylistEntryDrag?
    /// Where the pointer is, in the list's space.
    @ObservationIgnored
    private(set) var pointerY: CGFloat = 0
    /// Where the list draws each row it has on screen, by position id.
    @ObservationIgnored
    var rowSpans: [String: PlaylistRowSpan] = [:] {
        didSet { refreshTarget() }
    }
    /// What places the floating copy.
    @ObservationIgnored
    let floating = FloatingRowPointer()
    @ObservationIgnored
    private let logger = Logger.bae("PlaylistReorderDrag")
    /// The order the last drop wrote, until the write has returned and the
    /// read of the entries shows it. Unobserved: the list reads it in the
    /// runs that the read's new entries cause.
    @ObservationIgnored
    private var written: WrittenOrder?
    /// Counts the changes to `written` that no new entries would draw.
    private var writtenChanges = 0

    /// The list wrote `order` over its entries, which were in the order
    /// `before`.
    func wrote(_ order: [String], over before: [String]) {
        written = WrittenOrder(order: order, before: before)
    }

    /// The write returned: `succeeded` is false when the library keeps the
    /// entries as they were.
    func writeReturned(succeeded: Bool) {
        written?.returned = true
        // The read can answer before the write returns, or not at all after a
        // failure: then no new entries follow to draw the rows.
        guard !succeeded || written?.read == true else { return }
        written = nil
        writtenChanges += 1
    }

    /// The entries' read gave another order.
    func entriesReordered() {
        written?.read = true
        if written?.returned == true { written = nil }
    }

    /// The order to draw `entries` in, or nil for their own: the written one
    /// while the write runs, and after it until the read shows the write. The
    /// write can return before the read does, and the entries then are still
    /// in the order before the drop.
    func writtenOrder(over entries: [BridgePlaylistEntryRow]) -> [String]? {
        _ = writtenChanges
        guard let written,
            !written.returned
                || entries.map(\.positionId) == written.before
        else {
            return nil
        }
        return written.order
    }

    /// The person's pointer, which took hold of `entry`'s row at `start`, is
    /// at `y`.
    func move(
        _ entry: BridgePlaylistEntryRow,
        from start: CGFloat,
        to y: CGFloat
    ) {
        pointerY = y
        if lifted == nil {
            guard let span = rowSpans[entry.positionId] else {
                logger.error(
                    "the dragged row \(entry.positionId) has no place: the drag does not begin"
                )
                return
            }
            lifted = PlaylistEntryDrag(
                entry: entry,
                grab: start - span.minY,
                height: span.height
            )
        }
        guard let lifted else { return }
        floating.follow(top: y - lifted.grab)
        refreshTarget()
    }

    /// The person let go: the entry that was dragged and where it goes, or
    /// nil when it stays where it is.
    func end() -> (entry: BridgePlaylistEntryRow, target: PlaylistEntryTarget)?
    {
        guard let finished = lifted else { return nil }
        lifted = nil
        guard
            let target = finished.landing(over: rowSpans, pointerY: pointerY)
        else {
            return nil
        }
        return (finished.entry, target)
    }

    /// Works out where the dragged entry would go, and gives it to the drag
    /// when it changed.
    private func refreshTarget() {
        guard let current = lifted else { return }
        let target = current.landing(over: rowSpans, pointerY: pointerY)
        if target != current.target { lifted?.target = target }
    }
}

/// An order a drop wrote, and how far its write has come.
private struct WrittenOrder {
    let order: [String]
    /// The entries' order when the drop wrote.
    let before: [String]
    var returned = false
    /// Whether the read gave another order since the drop.
    var read = false
}

/// The top and bottom of a drawn row in the list's space.
struct PlaylistRowSpan: Equatable {
    let minY: CGFloat
    let maxY: CGFloat

    init(_ frame: CGRect) {
        minY = frame.minY
        maxY = frame.maxY
    }

    var midY: CGFloat { (minY + maxY) / 2 }
    var height: CGFloat { maxY - minY }
}

/// The entry the person is dragging, where in its row the pointer took hold,
/// and the row's height, in the list's own space.
struct PlaylistEntryDrag {
    let entry: BridgePlaylistEntryRow
    let grab: CGFloat
    let height: CGFloat
    /// Where the entry would go: it changes only when the pointer moves the
    /// copy over another row's half.
    var target: PlaylistEntryTarget?

    /// The row the dragged copy's middle is over, from the rows' `spans`,
    /// and whether the entry goes before or after it; nil while the middle
    /// is over the dragged entry's own row or over no row.
    func landing(
        over spans: [String: PlaylistRowSpan],
        pointerY: CGFloat
    ) -> PlaylistEntryTarget? {
        let middle = pointerY - grab + height / 2
        guard let target = PlaylistEntryTarget(at: middle, over: spans),
            target.beside != entry.positionId
        else {
            return nil
        }
        return target
    }
}

/// Where a dropped entry or track goes: just before or just after the entry
/// `beside`, and the y of the row edge the line marks.
struct PlaylistEntryTarget: Equatable {
    let beside: String
    let after: Bool
    let edge: CGFloat

    /// The place by the row at `y` among the rows' `spans`: after the row
    /// when `y` is in its lower half, else before it; nil over no row.
    init?(at y: CGFloat, over spans: [String: PlaylistRowSpan]) {
        guard
            let (positionId, span) = spans.first(where: {
                $0.value.minY <= y && y < $0.value.maxY
            })
        else {
            return nil
        }
        beside = positionId
        after = y >= span.midY
        edge = after ? span.maxY : span.minY
    }

    /// The place core is sent.
    var place: BridgeBesideEntry {
        after ? .after(positionId: beside) : .before(positionId: beside)
    }

    /// The order of `rows`' ids with `moved` at this place, which the list
    /// draws until the move's write returns.
    func order(
        moving moved: BridgePlaylistEntryRow,
        in rows: [BridgePlaylistEntryRow]
    ) -> [String] {
        if let order = place.order(rows, moving: moved) {
            return order.map(\.positionId)
        }
        // The row the drop is beside left the list, so the entry goes last.
        return rows.map(\.positionId).filter { $0 != moved.positionId } + [
            moved.positionId
        ]
    }
}
