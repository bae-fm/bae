import BaeKit
import Foundation
import MacComponents

/// A lane's geometry in the pane coordinate space, captured off the live
/// layout. The row pitch is not read back from it: the rows region is a lazy
/// stack, so the part of its measured height that is not built yet is
/// SwiftUI's estimate. Rows are sized to `QueueSection.rowHeight` instead, and
/// `rowCount` says whether this lane has any rows to map a cursor onto.
/// `appendFrame` is the lane's trailing zone: the region past the last row
/// that targets an insert-at-end — the whole target when the lane has no rows
/// at all.
private struct QueueLaneGeometry {
    var rowsFrame: CGRect = .null
    var rowCount: Int = 0
    var appendFrame: CGRect = .null
}

/// The in-flight reorder drag. Owned by the row's own `DragGesture` — no
/// AppKit drag session, no floating drag image, no item providers: the lane
/// draws a copy of the row under the cursor, a line marks the gap it will land
/// in while no sibling row moves, and the gesture's `onEnded` is the one deterministic
/// end-of-drag signal (releases, including outside the pane, always deliver
/// it).
private struct ActiveQueueDrag {
    let lane: BridgeQueueLane
    /// The row that was grabbed. The floating copy draws this value, never a
    /// lookup by index: the canonical index the row started at belongs to
    /// whichever row moves into it the moment core echoes a reorder.
    let item: BridgeQueueEntry
    /// The dragged row's canonical index in its lane at drag start (display
    /// order equals canonical order at that moment — no permutation is live).
    let startSlot: Int
    /// Cursor offset from the row's top at grab time, so the row keeps its
    /// grip point under the cursor instead of snapping its top edge there.
    let grabAnchorY: CGFloat
}

/// What the cursor is over, which the lanes read to draw the drop line: the
/// slot of the dragged row's lane, clamped to the lane (nil while the lane
/// has no rows), and where a context row over the manual lane would go. Kept
/// apart from `ActiveQueueDrag`, which the whole queue tab reads, and set
/// only when it changes.
private struct DragTargets: Equatable {
    var slot: Int?
    var manual: ManualTarget?
}

/// Where a context row dragged over the manual lane would go, once the
/// cursor is over the manual lane's rows or its trailing zone. A row's gap is
/// the one the cursor is nearest, before it is clamped to the lane's count.
enum ManualTarget: Equatable {
    case gap(Int)
    case append
}

/// A committed reorder kept on screen until its write returns: the move, and
/// which commit it was.
private struct HeldReorder {
    let move: QueueRowMove
    let commit: Int
}

/// The released row while it glides from where the cursor let go of it into
/// the slot it lands in. The floating copy keeps drawing it for that stretch
/// (the in-place row stays hidden), so the release reads as the row settling
/// rather than vanishing under the cursor and reappearing at its slot.
private struct SettlingQueueRow {
    let lane: BridgeQueueLane
    /// The released row, as grabbed — see `ActiveQueueDrag.item`.
    let item: BridgeQueueEntry
    /// The row's canonical index at grab time: what a held reorder's order
    /// names it by.
    let startSlot: Int
    /// The display slot the row settles into: its start slot, or the slot a
    /// held reorder placed it at.
    var landingSlot: Int
}

/// One row of a lane moved from canonical index `from` to display slot `to`,
/// the rest keeping their order around it: the only reorder a drag makes. A
/// lane's display order while a drag or a held reorder is live is this move,
/// read one slot at a time, so it costs the same however many rows the lane
/// has.
struct QueueRowMove: Equatable {
    let from: Int
    let to: Int
    /// The lane's row count the move was made over; a lane of another
    /// length no longer has these slots.
    let count: Int

    /// The canonical index of the row shown at `displaySlot`.
    func source(at displaySlot: Int) -> Int {
        if displaySlot == to {
            return from
        }
        if from < to, (from..<to).contains(displaySlot) {
            return displaySlot + 1
        }
        if to < from, ((to + 1)...from).contains(displaySlot) {
            return displaySlot - 1
        }
        return displaySlot
    }

    /// The display slot the row at canonical index `source` is shown at.
    func displaySlot(of source: Int) -> Int {
        if source == from {
            return to
        }
        if from < to, ((from + 1)...to).contains(source) {
            return source - 1
        }
        if to < from, (to..<from).contains(source) {
            return source + 1
        }
        return source
    }
}

/// What the source lane draws as the floating copy: the grabbed row itself
/// and the top of the copy relative to the lane's rows region.
struct QueueFloatingRow: Equatable {
    let item: BridgeQueueEntry
    let top: CGFloat
}

/// Shared drag state for both `QueueSection`s: the active gesture, the row
/// settling after a release, each lane's measured geometry, and the
/// post-commit hold. The drop line and the cross-lane insertion gap are
/// derived from the cursor and the geometry — there is no stored permutation
/// to go stale when the queue changes mid-drag.
///
/// The cursor's position reaches no observed state: each move places the
/// floating row in AppKit (`FloatingRowPointer`) and works out the slot the
/// cursor is over, which an observed property takes only when it changes. So
/// a step of the drag reruns a lane's body only when the drop gap moves to
/// another row.
@MainActor
@Observable
final class QueueDragCoordinator {
    private var active: ActiveQueueDrag?
    private var settling: SettlingQueueRow?
    /// The cursor's position in pane space, which the gesture updates at each
    /// move; no body reads it.
    @ObservationIgnored
    private var location = CGPoint.zero
    private var targets = DragTargets()
    /// Places each lane's floating row.
    @ObservationIgnored
    private let manualPointer = FloatingRowPointer()
    @ObservationIgnored
    private let contextPointer = FloatingRowPointer()
    /// The lanes' measured geometry. No body reads it: the slot and the
    /// manual target above are worked out from it when the cursor moves.
    @ObservationIgnored
    private var geometry: [BridgeQueueLane: QueueLaneGeometry] = [:]
    /// A committed reorder, held per lane so the rows stay put from the
    /// gesture ending until the reorder's write returns. Then the lane draws
    /// its rows, which show what is stored.
    private var held: [BridgeQueueLane: HeldReorder] = [:]
    /// How many reorders have been held, which names each commit.
    private var commits = 0
    /// The manual lane's row count, mirrored here by `MacQueuePanel` so the context
    /// section's gesture — which can't see the manual section's props — has it
    /// for cross-lane gap math.
    var manualGapCount = 0

    var isDragging: Bool { active != nil }

    /// Whether `lane` hosts the live drag — its section must also win the
    /// z-order between SECTIONS, or a row dragged across the boundary renders
    /// underneath the sibling section's rows (zIndex only arbitrates among
    /// siblings, and the sections are siblings of each other).
    func isDragSource(_ lane: BridgeQueueLane) -> Bool {
        active?.lane == lane
    }

    /// Whether the live drag is a context row currently aimed at the manual
    /// lane. While it is, the context lane drops its permutation — its rows
    /// sit in canonical order, since the row is leaving them — and the manual
    /// lane's insertion line marks where the track would land. The dragged row
    /// keeps following the cursor throughout.
    var isCrossLaneTargeting: Bool {
        manualInsertGap(manualCount: manualGapCount) != nil
    }

    /// The entry whose in-place row `lane` hides because the floating copy is
    /// drawing it — the dragged row while a drag is live, the released row
    /// while it settles — else `nil`.
    func floatingEntryId(in lane: BridgeQueueLane) -> String? {
        if let active, active.lane == lane {
            return active.item.id
        }
        if let settling, settling.lane == lane {
            return settling.item.id
        }
        return nil
    }

    /// What places `lane`'s floating row from the pointer.
    func pointer(for lane: BridgeQueueLane) -> FloatingRowPointer {
        switch lane {
        case .manual: manualPointer
        case .context: contextPointer
        }
    }

    func setRowsGeometry(_ lane: BridgeQueueLane, frame: CGRect, rowCount: Int)
    {
        var geo = geometry[lane] ?? QueueLaneGeometry()
        geo.rowsFrame = frame
        geo.rowCount = rowCount
        if geometry[lane]?.rowsFrame != geo.rowsFrame
            || geometry[lane]?.rowCount != geo.rowCount
        {
            geometry[lane] = geo
            refreshTargets()
        }
    }

    func setAppendFrame(_ lane: BridgeQueueLane, frame: CGRect) {
        var geo = geometry[lane] ?? QueueLaneGeometry()
        geo.appendFrame = frame
        if geometry[lane]?.appendFrame != geo.appendFrame {
            geometry[lane] = geo
            refreshTargets()
        }
    }

    func begin(
        lane: BridgeQueueLane,
        item: BridgeQueueEntry,
        startSlot: Int,
        location: CGPoint
    ) {
        guard active == nil else {
            return
        }
        // A new grab cuts a still-settling release short: the copy now draws
        // this row, and the settled row's in-place view is shown again.
        settling = nil
        let rowTop: CGFloat
        if let geo = geometry[lane] {
            rowTop =
                geo.rowsFrame.minY + CGFloat(startSlot)
                * QueueSection.rowHeight
        }
        else {
            rowTop = location.y
        }
        self.location = location
        active = ActiveQueueDrag(
            lane: lane,
            item: item,
            startSlot: startSlot,
            grabAnchorY: location.y - rowTop
        )
        refreshTargets()
    }

    /// The cursor moved: the floating row follows it in AppKit, and the
    /// observed targets change only when the cursor is over another slot.
    func update(location: CGPoint) {
        guard active != nil else { return }
        self.location = location
        refreshTargets()
    }

    /// Places the floating row under the cursor, and works out the slot under
    /// the cursor and the manual lane's target, which the drag takes only when
    /// one changed.
    private func refreshTargets() {
        guard let active else {
            if targets != DragTargets() { targets = DragTargets() }
            return
        }
        if let top = floatingTop(in: active.lane) {
            pointer(for: active.lane).follow(top: top)
        }
        let current = DragTargets(
            slot: slotUnder(active),
            manual: manualTarget(of: active)
        )
        if current != targets { targets = current }
    }

    private func slotUnder(_ active: ActiveQueueDrag) -> Int? {
        guard let geo = geometry[active.lane], geo.rowCount > 0 else {
            return nil
        }
        let pitch = QueueSection.rowHeight
        let rel =
            (location.y - active.grabAnchorY + pitch / 2
                - geo.rowsFrame.minY) / pitch
        return min(max(Int(rel.rounded(.down)), 0), geo.rowCount - 1)
    }

    /// Where a context row over the manual lane would go: the nearest
    /// between-row gap over its rows, or its end past them or when the lane
    /// has no rows, where its trailing zone is the whole target.
    private func manualTarget(of active: ActiveQueueDrag) -> ManualTarget? {
        guard active.lane == .context, let manual = geometry[.manual] else {
            return nil
        }
        if manual.rowCount > 0, location.y < manual.rowsFrame.maxY {
            let rel =
                (location.y - manual.rowsFrame.minY) / QueueSection.rowHeight
            return .gap(max(Int(rel.rounded()), 0))
        }
        if manual.appendFrame.contains(
            CGPoint(x: manual.appendFrame.midX, y: location.y)
        ) {
            return .append
        }
        return nil
    }

    /// The slot the dragged row would take in its own lane: the slot under the
    /// cursor, clamped to the lane.
    func gapSlot(count: Int) -> Int? {
        guard let active, let slot = targets.slot,
            active.startSlot < count
        else {
            return nil
        }
        return min(slot, count - 1)
    }

    /// The move the lane's display order shows: the held post-commit one while
    /// its write has not returned, else none, so the lane shows canonical
    /// order. A live drag moves no row: the lane marks where the row will
    /// go with a line (`dropGap`). Derived against the CURRENT `count`, so a queue change
    /// can never leave a move over slots the lane no longer has.
    func displayMove(for lane: BridgeQueueLane, count: Int) -> QueueRowMove? {
        if let hold = held[lane], hold.move.count == count {
            return hold.move
        }
        return nil
    }

    /// The move a release of the live same-lane drag makes: the row from its
    /// start slot to the slot under the cursor, or none when it would land
    /// where it is or the drag is aimed at the manual lane.
    private func dragMove(count: Int) -> QueueRowMove? {
        guard let active, !isCrossLaneTargeting,
            let slot = gapSlot(count: count), slot != active.startSlot
        else {
            return nil
        }
        return QueueRowMove(from: active.startSlot, to: slot, count: count)
    }

    /// The between-row gap (0...count) the live same-lane drag will drop its
    /// row into, which the lane draws as a line over the gap; `nil` when the
    /// release would leave the row where it is, or the drag is aimed at the
    /// manual lane. The row after the gap is the lane's canonical row at this
    /// index, whichever way the row moves.
    func dropGap(in lane: BridgeQueueLane, count: Int) -> Int? {
        guard let active, active.lane == lane,
            let move = dragMove(count: count)
        else {
            return nil
        }
        return move.to > move.from ? move.to + 1 : move.to
    }

    /// The row `lane` draws as a floating copy over its rows region: under
    /// the cursor while a drag is live there, at its landing slot while a
    /// released row settles. `nil` in any lane that has neither.
    func floatingRow(in lane: BridgeQueueLane) -> QueueFloatingRow? {
        if let active, active.lane == lane, let top = floatingTop(in: lane) {
            return QueueFloatingRow(item: active.item, top: top)
        }
        if let settling, settling.lane == lane {
            return QueueFloatingRow(
                item: settling.item,
                top: CGFloat(settling.landingSlot) * QueueSection.rowHeight
            )
        }
        return nil
    }

    /// The top of the live drag's row in `lane`'s rows region, under the
    /// cursor; nil when `lane` hosts no drag.
    private func floatingTop(in lane: BridgeQueueLane) -> CGFloat? {
        guard let active, active.lane == lane, let geo = geometry[lane] else {
            return nil
        }
        return location.y - active.grabAnchorY - geo.rowsFrame.minY
    }

    /// Where a context-row drag currently hovers in the MANUAL lane: the
    /// between-row gap (0...count) its track would insert at, or `nil` when
    /// the drag isn't a context row over the manual lane. The manual section
    /// renders its insertion line here; releasing commits the enqueue.
    func manualInsertGap(manualCount: Int) -> Int? {
        switch targets.manual {
        case .gap(let gap): return min(gap, manualCount)
        case .append: return manualCount
        case nil: return nil
        }
    }

    /// End the drag, resolving what (if anything) to commit. The caller (the
    /// source lane's section, which owns the command callbacks and `itemAt`)
    /// executes the outcome; `reorder` holds the move here until its write
    /// returns.
    ///
    /// A same-lane release starts the row settling: the copy glides from the
    /// cursor into the row's start slot — or, once the caller holds a
    /// reorder, the slot that hold places it at — until the caller reports
    /// the release animation `settled()`. A cross-lane release settles
    /// nothing: the track lands in the other lane when the snapshot echoes,
    /// and the source row is back in place at once.
    func finish(count: Int) -> Outcome {
        guard let active else {
            return .none
        }
        defer {
            self.active = nil
            refreshTargets()
        }
        if let gap = manualInsertGap(manualCount: manualGapCount) {
            return .insertIntoManual(
                trackId: active.item.track.trackId,
                gap: gap
            )
        }
        if active.startSlot < count {
            settling = SettlingQueueRow(
                lane: active.lane,
                item: active.item,
                startSlot: active.startSlot,
                landingSlot: active.startSlot
            )
        }
        guard let move = dragMove(count: count) else {
            return .none
        }
        return .reorder(entryId: active.item.id, move: move, lane: active.lane)
    }

    /// Keep a committed reorder on screen until its write returns, and return
    /// which commit it is: the caller passes that number to
    /// `reorderReturned` when the write returns. The floating copy of the
    /// released row moves into the slot the move places it at.
    @discardableResult
    func hold(_ move: QueueRowMove, lane: BridgeQueueLane) -> Int {
        commits += 1
        held[lane] = HeldReorder(move: move, commit: commits)
        if let settling, settling.lane == lane {
            self.settling?.landingSlot = move.displaySlot(
                of: settling.startSlot
            )
        }
        return commits
    }

    /// The write for `commit` returned, having `moved` the row or not: the
    /// lane draws its rows, which show the row where the library stores it,
    /// so a move that failed never stays on screen. When a later drop has
    /// replaced this commit, this call does nothing.
    func reorderReturned(
        _ lane: BridgeQueueLane,
        commit: Int,
        moved: Bool
    ) {
        guard held[lane]?.commit == commit else {
            return
        }
        held[lane] = nil
        // A row that didn't move makes the settling copy glide back to its
        // start slot, not the slot the refused move placed it at.
        if !moved, let settling, settling.lane == lane {
            self.settling?.landingSlot = settling.startSlot
        }
    }

    /// The release animation finished: the settled row's in-place view is
    /// shown again and the floating copy is dropped.
    func settled() {
        settling = nil
    }

    enum Outcome {
        case none
        case reorder(entryId: String, move: QueueRowMove, lane: BridgeQueueLane)
        case insertIntoManual(trackId: String, gap: Int)
    }
}
