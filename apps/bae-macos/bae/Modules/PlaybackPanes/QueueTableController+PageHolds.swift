import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews

/// What the table tells the lane's list of what it shows, and the places of the
/// list that it holds.
extension QueueTableController {
    /// A scroll or a resize brings other rows into view.
    @objc
    func clipViewMoved() {
        motion.scrolled()
        bringListUpToDate()
    }

    /// Tell the lane's list what the table shows: the track it can keep in
    /// place, whether it keeps it, and the rows in view.
    func bringListUpToDate() {
        keep?(topTrack)
        holdRowsInView()
    }

    /// What [`bridgeQueueTopRow`] says to report of what's playing from, with
    /// the row kept from the drop while a move's write is out. The table keeps
    /// a reported row while a row of that list, moved or not, is at the top
    /// edge, below the table's top: a heading or an Up Next entry on top stays
    /// in place while the list's rows move under it.
    private var topTrack: QueueTopTrack {
        let visible = table.rows(in: table.visibleRect)
        let onScreen = (visible.location..<NSMaxRange(visible))
            .compactMap { index in
                rows.indices.contains(index)
                    ? origin.place(of: rows[index]) : nil
            }
        let onTop = rowOnTop
        // The rows of a list replaced since the drop say nothing of the new
        // one.
        let answer = bridgeQueueTopRow(
            lane: origin.lane,
            kept: origin.context?.epoch == content?.context?.list?.epoch
                ? held[.context]?.kept : nil,
            onScreenStart: UInt32(onScreen.first ?? 0),
            onScreenEnd: UInt32(onScreen.last.map { $0 + 1 } ?? 0),
            rowOnTop: scrollView.contentView.bounds.minY > 0
                && rows.indices.contains(onTop)
                && rows[onTop].contextSource != nil
        )
        return QueueTopTrack(answer) { drawnPlace(Int($0)) }
    }

    /// The row of what's playing from at `source` as a place in its list. Rows
    /// that a drop holds can be of a list replaced since, whose moves say
    /// nothing about the new one, so there the source is the place.
    private func drawnPlace(_ source: Int) -> DrawnListPlace? {
        guard let list = content?.context?.list, let drawn = origin.context
        else { return nil }
        return DrawnListPlace(
            row: source,
            movedSince: drawn.epoch == list.epoch
                ? drawn.movedSince : list.topRowMovedBy()
        )
    }

    /// Each context row in view holds its place in the lane's list, which has
    /// the list read the rows around it; a row leaving the view lets its hold
    /// go. The table holds the places, not the rows' views, so a row whose
    /// place changes and whose content doesn't runs no body.
    private func holdRowsInView() {
        guard let list = content?.context?.list else {
            releasePages()
            return
        }
        let moved = list.topRowMovedBy()
        let range = table.rows(in: table.visibleRect)
        let places = (range.location..<NSMaxRange(range))
            .compactMap { index -> Int? in
                guard rows.indices.contains(index),
                    let source = rows[index].contextSource
                else { return nil }
                return drawnPlace(source)?.row(movedBy: moved)
            }
        rowHolds.hold(Set(places)) { place in
            Task { await list.holdRow(place) }
        }
    }

    /// Lets go of every place the table holds: the lane's list was replaced,
    /// or the table is going away.
    func releasePages() {
        rowHolds.releaseAll()
    }
}
