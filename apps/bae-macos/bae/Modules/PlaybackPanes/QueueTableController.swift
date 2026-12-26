import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import OSLog
import SwiftUI

private let logger = Logger.bae("QueueTable")

/// The entry of the drag that started in the table, until the drag ends.
private struct DraggedEntry {
    let lane: BridgeQueueLane
    /// The entry as its row showed it when the drag started.
    let item: BridgeQueueEntry
    /// The index among its lane's rows of the row that the table moves as the
    /// dragged one, which the rows that the table removes and inserts above
    /// it move; nil once the table has removed it.
    var index: Int?
}

/// Owns the queue's table: it makes the rows from the lanes, applies a change
/// of them as the table's own row insertions, removals and moves, keeps the
/// rows on screen where they are as rows come or go above them, holds the
/// places of the context rows in view, and takes the drags that start in a row
/// and the drops over the table.
@MainActor
final class QueueTableController: NSObject {
    let scrollView = QueueScrollView()
    let table = QueueNSTableView()

    private var content: QueueTableContent?
    private var actions: QueueTableActions?
    private var keep: (@MainActor (QueueTopTrack) -> Void)?
    private var surroundings: QueueTableSurroundings?
    private var hostGeneration = 0
    private(set) var rows: [QueueTableRow] = []
    private var layout = QueueTableLayout(
        manualStart: 1,
        manualCount: 0,
        context: nil
    )
    private var origin = QueueRowOrigin(context: nil, dragged: [])
    /// The rows of each lane with a reorder whose write has not returned,
    /// without the entries removed since.
    private var held: [BridgeQueueLane: HeldRows] = [:]
    private var dragged: DraggedEntry?
    /// Entries the person removed whose writes have not returned, which the
    /// rows leave out. An entry id never names a later row.
    private var removing: Set<String> = []
    private let insertLine = QueueInsertLine()
    private let measurer = QueueRowMeasurer()
    private let rowHover = QueueRowHover()
    /// Each context row in view's hold on its place in the lane's list.
    private let rowHolds = TaskHolds<Int>()

    override init() {
        super.init()
        table.dataSource = self
        table.delegate = self
        table.onDragEnd = { [weak self] in self?.hideLine() }
        scrollView.documentView = table
        scrollView.observeClipViewChanges(
            self,
            selector: #selector(clipViewMoved)
        )
    }

    /// Takes the lanes and what the person can do with them, and brings the
    /// table to show them.
    func update(
        content: QueueTableContent,
        actions: QueueTableActions,
        fit: @escaping @MainActor (CGFloat) -> Void,
        keep: @escaping @MainActor (QueueTopTrack) -> Void,
        inside surroundings: QueueTableSurroundings
    ) {
        let first = self.content == nil
        // The holds read around rows of the list they were taken on.
        if content.context?.list?.epoch != self.content?.context?.list?.epoch {
            releasePages()
        }
        self.content = content
        self.actions = actions
        self.keep = keep
        if surroundings.displayScale != self.surroundings?.displayScale
            || !surroundings.hosted.installsTheSame(
                as: self.surroundings?.hosted
            )
        {
            hostGeneration += 1
        }
        self.surroundings = surroundings
        scrollView.onHeight = { height in
            MainActor.assumeIsolated { fit(height) }
        }
        reconcile(reloading: first)
    }

    // MARK: - Rows

    private func lane(_ id: BridgeQueueLane) -> QueueLane? {
        switch id {
        case .manual: content?.manual
        case .context: content?.context
        }
    }

    /// The rows of `lane` as shown: as a drop left them while its write is
    /// out, otherwise as the lane has them, and in both without the entries
    /// the person removed.
    private func entryRows(of lane: QueueLane) -> [QueueTableRow] {
        let rows =
            held[lane.id]?.rows
            ?? (0..<lane.count)
            .map { .entry(lane.id, source: $0, entry: lane.itemAt($0)) }
        return rows.filter { !isRemoving($0) }
    }

    /// Whether `row` shows an entry whose removal has not returned.
    private func isRemoving(_ row: QueueTableRow) -> Bool {
        row.entryId.map { removing.contains($0) } ?? false
    }

    private func makeRows() -> (rows: [QueueTableRow], layout: QueueTableLayout)
    {
        guard let content else {
            return ([], layout)
        }
        // A lane with no label and no controls has no heading.
        var rows: [QueueTableRow] =
            content.manual.hasHeader
            ? [.header(.manual)] : []
        let manual = entryRows(of: content.manual)
        let manualStart = rows.count
        rows += manual
        var made = QueueTableLayout(
            manualStart: manualStart,
            manualCount: manual.count,
            context: nil
        )
        if let context = content.context {
            rows.append(.header(.context))
            let entries = entryRows(of: context)
            made.context = (rows.count, entries.count)
            rows += entries
            if content.failure != nil { rows.append(.failure) }
        }
        return (rows, made)
    }

    /// Brings the table's rows to the lanes: a row that left goes with the
    /// table's removal animation when the person removed it, the others with
    /// none. The rows on screen stay where they are as rows come or go above
    /// them. `dropped` says that the change shows where the person dropped a
    /// row. `returned` is the source of the row kept from a drop whose write
    /// this change shows as returned.
    private func reconcile(
        reloading: Bool = false,
        dropped: Bool = false,
        returned: Int? = nil
    ) {
        defer { bringListUpToDate() }
        let (new, newLayout) = makeRows()
        // Read with the entries, so that the two agree.
        let newOrigin = makeOrigin()
        let old = rows
        let oldLayout = layout
        let oldOrigin = origin
        rows = new
        layout = newLayout
        origin = newOrigin
        if reloading || table.window == nil {
            table.reloadData()
            return
        }
        // A removed entry's row stands for no other, so the table removes it
        // and not an unread row beside it.
        let difference = new.difference(from: old) {
            !isRemoving($0) && !isRemoving($1) && $0.stands(for: $1)
        }
        followDraggedRow(through: difference, from: oldLayout)
        // Core can move the kept row with each row standing for the one that
        // was at its index, as unread rows do.
        guard !difference.isEmpty || oldOrigin.context != origin.context
        else {
            refreshVisibleRows()
            return
        }
        let kept =
            dropped
            ? keptRowOfDrop(through: difference)
            : keptRow(
                through: difference,
                from: old,
                madeFrom: oldOrigin,
                returned: returned
            )
        keepingRow(kept, through: difference) {
            table.beginUpdates()
            // The table applies each removal to the rows as the earlier ones
            // left them, so the removals go from the last row to the first.
            for case .remove(let offset, let row, _) in difference.removals
                .reversed()
            {
                table.removeRows(
                    at: [offset],
                    withAnimation: isRemoving(row)
                        ? [.slideUp, .effectFade] : []
                )
            }
            for case .insert(let offset, _, _) in difference.insertions {
                table.insertRows(at: [offset], withAnimation: [])
            }
            table.endUpdates()
        }
        refreshVisibleRows()
    }

    /// Moves the dragged row's index with the rows that the table removes and
    /// inserts above it, as playback does under a drag.
    private func followDraggedRow(
        through difference: CollectionDifference<QueueTableRow>,
        from old: QueueTableLayout
    ) {
        guard let lane = dragged?.lane, let index = dragged?.index else {
            return
        }
        guard let oldStart = old.entries(of: lane)?.start,
            let start = layout.entries(of: lane)?.start
        else {
            dragged?.index = nil
            return
        }
        dragged?.index = difference.offset(after: oldStart + index)
            .map { $0 - start }
    }

    /// Asks the heights of the measured rows again, which depend on the
    /// column's width: a heading wraps in a narrow table.
    private func remeasureHeights() {
        let measured = IndexSet(
            rows.indices.filter { rows[$0].hasMeasuredHeight }
        )
        guard !measured.isEmpty else { return }
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0
            table.noteHeightOfRows(withIndexesChanged: measured)
        }
    }

    /// Draws each shown row again from its row's current value: a row that
    /// loaded, a heading whose lane changed.
    private func refreshVisibleRows() {
        let visible = table.rows(in: table.visibleRect)
        guard visible.length > 0 else { return }
        var heights = IndexSet()
        for index in visible.location..<NSMaxRange(visible)
        where rows.indices.contains(index) {
            if let cell = table.view(
                atColumn: 0,
                row: index,
                makeIfNecessary: false
            ) as? QueueRowCell {
                if configure(cell, row: rows[index]),
                    rows[index].hasMeasuredHeight
                {
                    heights.insert(index)
                }
            }
        }
        if !heights.isEmpty {
            table.noteHeightOfRows(withIndexesChanged: heights)
        }
    }

    /// Removes the entry from the rows at once, with the table's removal
    /// animation, and asks core to remove it.
    private func remove(_ id: String) {
        guard let actions else {
            logger.reportBug(
                operation: "remove a queue entry",
                detail: "the queue's table has no actions to remove \(id)",
                to: surroundings?.bugReporter
            )
            return
        }
        removing.insert(id)
        reconcile()
        UnansweredCommand.task(counting: surroundings?.commandCount) {
            [weak self] in
            do {
                try await actions.onRemove(id)
                self?.takeFromHeldRows(id)
            }
            catch {
                actions.onWriteFailed(error)
            }
            self?.removeReturned(id)
        }
    }

    /// Core removed `id`, so a held move's rows, kept from before that, lose
    /// its row.
    private func takeFromHeldRows(_ id: String) {
        for lane in held.keys {
            held[lane]?.rows.removeAll { $0.entryId == id }
        }
    }

    /// The write for the removal of `id` returned: the rows show what is
    /// stored, so an entry whose removal failed comes back.
    private func removeReturned(_ id: String) {
        removing.remove(id)
        reconcile()
    }
}

// MARK: - The row kept in place

extension QueueTableController {
    /// What the rows are made from now, besides the lanes' entries.
    fileprivate func makeOrigin() -> QueueRowOrigin {
        QueueRowOrigin(
            context: held[.context]?.context
                ?? content?.context?.list
                .map {
                    DrawnContext(
                        epoch: $0.epoch,
                        movedSince: $0.topRowMovedBy()
                    )
                },
            dragged: Set(held.values.map(\.dragged))
        )
    }

    /// Makes `change` to the table's rows, which `difference` describes, and
    /// keeps the row `kept`, at its index before and after the change, where
    /// it is on screen. With no such row the table keeps its offset.
    fileprivate func keepingRow(
        _ kept: (old: Int, new: Int)?,
        through difference: CollectionDifference<QueueTableRow>,
        _ change: () -> Void
    ) {
        guard let kept, difference.appliesAtOnce(keeping: kept) else {
            change()
            return
        }
        let offset =
            table.rect(ofRow: kept.old).minY
            - scrollView.contentView.bounds.minY
        // The rows on screen do not move, so nothing is left to animate.
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0
            change()
            scrollView.scrollVertically(
                to: table.rect(ofRow: kept.new).minY - offset
            )
        }
    }

    /// The row that a change of `old` keeps where it is on screen, at its
    /// index before and after: the first one from the top edge down that no
    /// drop moved. Nil when the table keeps its offset: at its top, where
    /// rows that come above the first one show, and when another list
    /// replaced the one whose row is on top.
    ///
    /// A row of what's playing from is found by its place, as far down the
    /// list as core moved it; the row there takes the place of one that is
    /// gone. When a drop's write returns, that row is the one kept from the
    /// drop (`returned`), which core followed until then, on screen or not.
    /// The comparison of the rows finds any other row, and one with no row at
    /// its place, and when the change takes it, the nearest one above it that
    /// stays is kept, so that the rows under it close up as they do further
    /// down.
    fileprivate func keptRow(
        through difference: CollectionDifference<QueueTableRow>,
        from old: [QueueTableRow],
        madeFrom oldOrigin: QueueRowOrigin,
        returned: Int?
    ) -> (old: Int, new: Int)? {
        let top = scrollView.contentView.bounds.minY
        guard top > 0 else { return nil }
        let onTop = table.row(at: NSPoint(x: 0, y: top))
        guard old.indices.contains(onTop) else { return nil }
        let first =
            old[onTop...].firstIndex { !oldOrigin.isDragged($0) } ?? onTop
        if var source = old[first].contextSource,
            let drawn = oldOrigin.context, let now = origin.context
        {
            guard drawn.epoch == now.epoch else { return nil }
            var from = first
            if let returned,
                let index = oldOrigin.index(keptAt: returned, in: old)
            {
                (from, source) = (index, returned)
            }
            let place =
                DrawnListPlace(row: source, movedSince: drawn.movedSince)
                .row(movedBy: now.movedSince)
            if let index = contextRow(at: place) { return (from, index) }
        }
        return difference.stayingRow(from: first) {
            !oldOrigin.isDragged(old[$0])
        }
    }

    /// The row that the change of a drop keeps. The dropped row lands on
    /// screen, so a drop keeps the row above the top one, and a row dropped
    /// at the top shows there; a drop that moves the row above the top one
    /// keeps the top one.
    fileprivate func keptRowOfDrop(
        through difference: CollectionDifference<QueueTableRow>
    ) -> (old: Int, new: Int)? {
        let top = scrollView.contentView.bounds.minY
        guard top > 0 else { return nil }
        var first = table.row(at: NSPoint(x: 0, y: top))
        if difference.offset(after: first - 1) != nil { first -= 1 }
        return difference.stayingRow(from: first) { _ in true }
    }

    /// The index of the row of what's playing from at `place` that no drop
    /// moved.
    private func contextRow(at place: Int) -> Int? {
        rows.indices.first {
            rows[$0].contextSource == place && !origin.isDragged(rows[$0])
        }
    }
}

// MARK: - Page holds

extension QueueTableController {
    /// A scroll or a resize brings other rows into view.
    @objc
    private func clipViewMoved() {
        bringListUpToDate()
    }

    /// Tell the lane's list what the table shows: the track it can keep in
    /// place, whether it keeps it, and the rows in view.
    private func bringListUpToDate() {
        keep?(topTrack)
        holdRowsInView()
    }

    /// While a drop's write is out, the row of what's playing from kept from
    /// the drop, wherever the person scrolled it: core's sum says how far that
    /// row moved, and no other. Otherwise the first row of that list that no
    /// drop moved, from the top edge down, nil while none shows, which the
    /// table keeps while a row of that list, moved or not, is at the top edge,
    /// below the table's top. A heading or an Up Next entry on top stays in
    /// place while the list's rows move under it.
    private var topTrack: QueueTopTrack {
        let visible = table.rows(in: table.visibleRect)
        let onScreen = visible.location..<NSMaxRange(visible)
        // The rows of a list replaced since the drop say nothing of the new
        // one.
        if let source = held[.context]?.kept,
            origin.context?.epoch == content?.context?.list?.epoch,
            let index = origin.index(keptAt: source, in: rows),
            let place = drawnPlace(source)
        {
            return onScreen.contains(index)
                ? .onScreen(place, kept: true) : .offScreen(place)
        }
        let source = onScreen.lazy
            .filter { index in
                self.rows.indices.contains(index)
                    && !self.origin.isDragged(self.rows[index])
            }
            .compactMap { self.rows[$0].contextSource }
            .first
        let place = source.flatMap { drawnPlace($0) }
        let top = scrollView.contentView.bounds.minY
        let onTop = table.row(at: NSPoint(x: 0, y: top))
        let kept =
            top > 0 && place != nil && rows.indices.contains(onTop)
            && rows[onTop].contextSource != nil
        return .onScreen(place, kept: kept)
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

// MARK: - Row content

extension QueueTableController {
    private func rowView(
        for row: QueueTableRow,
        isHovered: @escaping () -> Bool = { false }
    ) -> AnyView {
        guard let content, actions != nil, let surroundings else {
            return AnyView(EmptyView())
        }
        switch row {
        case .header(let id):
            guard let lane = lane(id) else { return missingLane(id, of: row) }
            return surroundings.install(AnyView(QueueLaneHeader(lane: lane)))
        case .entry(let id, _, let entry):
            guard let lane = lane(id) else { return missingLane(id, of: row) }
            return surroundings.install(
                AnyView(
                    QueueEntryRowView(
                        item: entry,
                        picksIn: lane.picksIn,
                        isHovered: isHovered,
                        onSkipTo: { [weak self] in self?.actions?.onSkipTo($0)
                        },
                        onRemove: { [weak self] in self?.remove($0) }
                    )
                )
            )
        case .failure:
            guard let failure = content.failure else {
                return AnyView(EmptyView())
            }
            return surroundings.install(
                AnyView(
                    UpcomingFailureRow(
                        failure: failure.error,
                        onRetry: failure.retry
                    )
                )
            )
        }
    }

    /// The rows come from `content`'s lanes, so a row whose lane is missing is
    /// a bug: it is reported, and the row draws nothing.
    private func missingLane(
        _ id: BridgeQueueLane,
        of row: QueueTableRow
    ) -> AnyView {
        logger.reportBug(
            operation: "show the queue",
            detail: "the row \(row) has no \(id) lane",
            to: surroundings?.bugReporter
        )
        return AnyView(EmptyView())
    }

    /// What `row` is made from now.
    private func shown(_ row: QueueTableRow) -> QueueRowShown {
        let content: QueueRowShown.Content
        switch row {
        case .header(let id):
            let lane = self.lane(id)
            content = .header(
                lane: id,
                title: lane?.title,
                hasClear: (lane?.count ?? 0) > 0,
                shuffled: lane?.shuffled ?? false,
                hasShuffle: lane?.onSetShuffle != nil
            )
        case .entry(let id, _, let entry):
            content = .entry(lane: id, item: entry)
        case .failure:
            content = .failure(line: self.content?.failure?.error.line)
        }
        return QueueRowShown(content: content, hostGeneration: hostGeneration)
    }

    /// Gives `cell` the content of `row`, unless it already shows what the row
    /// is made from; returns whether it changed.
    @discardableResult
    private func configure(_ cell: QueueRowCell, row: QueueTableRow) -> Bool {
        let now = shown(row)
        let changed = cell.shown != now
        if changed {
            cell.shown = now
            let hover = cell.host.hoverCell
            cell.host.rootView = rowView(for: row) { hover.isHovered }
        }
        if case .entry(_, _, .some) = row {
            cell.host.trackHover(in: rowHover)
        }
        else {
            cell.host.trackHover(in: nil)
        }
        cell.host.beginsDrag = { [weak self, weak cell] event in
            guard let self, let cell else { return }
            beginDrag(from: cell, event: event)
        }
        return changed
    }
}

// MARK: - Dragging

extension QueueTableController {
    /// The drag of the row `cell` shows, which moves it within its lane or
    /// puts its track in the manual lane.
    private func beginDrag(from cell: QueueRowCell, event: NSEvent) {
        let row = table.row(for: cell)
        // The drag takes the entry the cell shows, which the person pressed.
        guard rows.indices.contains(row),
            case .entry(let id, let item?)? = cell.shown?.content,
            let start = layout.entries(of: id)?.start,
            held[id] == nil,
            // An entry whose removal has not returned is still in core's
            // lane but not in the rows, so the rows' places are not core's.
            removing.isEmpty
        else { return }
        dragged = DraggedEntry(lane: id, item: item, index: row - start)
        let pasteboardItem = NSPasteboardItem()
        pasteboardItem.setString(
            QueuePayload.rowText(
                lane: id == .manual ? .manual : .context,
                entryId: item.id,
                trackId: item.track.trackId
            ),
            forType: .queueEntry
        )
        let dragging = NSDraggingItem(pasteboardWriter: pasteboardItem)
        dragging.setDraggingFrame(cell.frame, contents: snapshot(of: cell))
        rowHover.clear()
        table.startRowDrag(dragging, event, self)
    }

    private func snapshot(of view: NSView) -> NSImage {
        let image = NSImage(size: view.bounds.size)
        guard let rep = view.bitmapImageRepForCachingDisplay(in: view.bounds)
        else { return image }
        view.cacheDisplay(in: view.bounds, to: rep)
        image.addRepresentation(rep)
        return image
    }

    private func payload(of info: NSDraggingInfo) -> QueuePayload? {
        QueuePayload(
            reading: info.draggingPasteboard,
            reportBug: reportDropBug
        )
    }

    /// What `payload` dropped before table row `row` does, and where the
    /// drop line goes.
    private func drop(
        _ payload: QueuePayload,
        before row: Int
    ) -> (drop: QueueDrop, line: Int)? {
        var startedHere = false
        if case .entry(_, let entryId, _) = payload {
            startedHere = entryId == dragged?.item.id
        }
        return layout.drop(payload, startedHere: startedHere, before: row)
    }

    /// The gap around the place `place` of `lane`, between the rows as the
    /// table draws them, which a drop of the entry `entryId` there names. Nil
    /// when the drop moves nothing: a row beside the gap is the entry's own,
    /// or neither row beside it has been read.
    private func gap(
        for entryId: String,
        at place: Int,
        in lane: (start: Int, count: Int)
    ) -> BridgeQueueGap? {
        let above = place > 0 ? rows[lane.start + place - 1].entryId : nil
        let below =
            place < lane.count ? rows[lane.start + place].entryId : nil
        guard above != entryId, below != entryId else { return nil }
        return bridgeQueueGap(above: above, below: below)
    }

    private func reportDropBug(_ detail: String) {
        logger.reportBug(
            operation: "take a drop",
            detail: detail,
            to: surroundings?.bugReporter
        )
    }

    private func showLine(before row: Int) {
        guard rows.indices.contains(row) || row == rows.count else { return }
        let y: CGFloat
        if row < rows.count {
            y = table.rect(ofRow: row).minY
        }
        else if let last = rows.indices.last {
            y = table.rect(ofRow: last).maxY
        }
        else {
            y = 0
        }
        insertLine.show(at: y, in: table)
    }

    func hideLine() {
        insertLine.hide()
    }

    /// Shows the dragged entry at the `id` lane's gap before its row `place`
    /// and asks core to move it there; false when the drop moves nothing, or
    /// when the table has no drag or actions for it, which is a bug.
    private func commitReorder(_ id: BridgeQueueLane, at place: Int) -> Bool {
        guard let dragged, let actions, let lane = layout.entries(of: id)
        else {
            reportDropBug("a reorder of the \(id) lane has no drag to move")
            return false
        }
        guard let gap = gap(for: dragged.item.id, at: place, in: lane) else {
            return false
        }
        // A drop made while another's write is out keeps that one's row, which
        // core follows already.
        let earlier = held[id]?.kept
        hold(dragged, at: place, in: lane)
        if id == .context {
            let top = table.row(
                at: NSPoint(x: 0, y: scrollView.contentView.bounds.minY)
            )
            held[id]?.kept =
                earlier ?? origin.sourceKept(of: rows, from: max(0, top))
        }
        bringListUpToDate()
        let entryId = dragged.item.id
        UnansweredCommand.task(counting: surroundings?.commandCount) {
            [weak self] in
            do {
                try await actions.onReorder(entryId, gap)
            }
            catch {
                actions.onWriteFailed(error)
            }
            self?.reorderReturned(id)
        }
        return true
    }

    /// Shows the dragged entry at its lane's gap before row `place`, and
    /// holds the lane's rows so. The table moves its own row when the row at
    /// the tracked index still draws the entry. Otherwise the table adds the
    /// entry at the gap and leaves out a row that has the entry's id.
    private func hold(
        _ dragged: DraggedEntry,
        at place: Int,
        in lane: (start: Int, count: Int)
    ) {
        let id = dragged.lane
        let range = lane.start..<lane.start + lane.count
        if let index = dragged.index,
            rows[lane.start + index].entryId == dragged.item.id
        {
            let to = place > index ? place - 1 : place
            let row = rows[lane.start + index]
            let move = [
                CollectionDifference<QueueTableRow>.Change
                    .remove(
                        offset: lane.start + index,
                        element: row,
                        associatedWith: nil
                    ),
                .insert(
                    offset: lane.start + to,
                    element: row,
                    associatedWith: nil
                ),
            ]
            guard let difference = CollectionDifference(move) else {
                preconditionFailure(
                    "one removal and one insertion make a difference"
                )
            }
            rows.remove(at: lane.start + index)
            rows.insert(row, at: lane.start + to)
            self.dragged?.index = to
            held[id] = HeldRows(
                rows: Array(rows[range]),
                dragged: dragged.item.id,
                context: origin.context
            )
            origin.dragged.insert(dragged.item.id)
            // The row moves to where it will stay: the table plays the move.
            keepingRow(
                keptRowOfDrop(through: difference),
                through: difference
            ) {
                table.moveRow(at: lane.start + index, to: lane.start + to)
            }
            refreshVisibleRows()
        }
        else {
            var moved = rows[range]
                .filter { $0.entryId != dragged.item.id }
            let at = rows[range].prefix(place)
                .count { $0.entryId != dragged.item.id }
            moved.insert(
                .entry(id, source: at, entry: dragged.item),
                at: at
            )
            held[id] = HeldRows(
                rows: moved,
                dragged: dragged.item.id,
                context: origin.context
            )
            reconcile(dropped: true)
        }
    }

    /// The write of the drop that holds `id`'s rows returned: the lane shows
    /// what is stored, so a move that failed never stays on screen.
    private func reorderReturned(_ id: BridgeQueueLane) {
        let returned = held[id]?.kept
        held[id] = nil
        reconcile(returned: returned)
    }

    private func take(tracksOf info: NSDraggingInfo, into gap: Int) {
        let items = info.draggingPasteboard.pasteboardItems ?? []
        let strings = items.compactMap { $0.string(forType: .string) }
        guard strings.count == items.count else {
            let detail = "a dropped item did not load as text"
            reportDropBug(detail)
            actions?
                .onDropFailed(
                    DisplayError(
                        line: localizedCoreString(
                            "core.error.category.internal"
                        )
                    )
                )
            return
        }
        // Each dropped string as it came: an album drag's payload, which the
        // receiver has core order, or a track's id.
        if !strings.isEmpty { actions?.onInsertTracks(strings, gap) }
    }
}

extension QueueTableRow {
    /// Whether the table asks the row's content for its height.
    fileprivate var hasMeasuredHeight: Bool {
        switch self {
        case .entry: false
        case .header, .failure: true
        }
    }
}

// MARK: - Data source and delegate

extension QueueTableController: NSTableViewDataSource, NSTableViewDelegate {
    func numberOfRows(in _: NSTableView) -> Int { rows.count }

    func tableView(_ tableView: NSTableView, heightOfRow row: Int) -> CGFloat {
        guard rows.indices.contains(row) else { return 0 }
        switch rows[row] {
        case .entry:
            return QueueRowMetrics.height
        case .header, .failure:
            return measurer.height(
                of: shown(rows[row]),
                width: tableView.tableColumns[0].width
            ) { rowView(for: rows[row]) }
        }
    }

    func tableView(
        _ tableView: NSTableView,
        viewFor _: NSTableColumn?,
        row: Int
    ) -> NSView? {
        guard rows.indices.contains(row) else { return nil }
        let cell =
            tableView.makeView(
                withIdentifier: QueueRowCell.identifier,
                owner: self
            ) as? QueueRowCell ?? QueueRowCell()
        configure(cell, row: rows[row])
        return cell
    }

    /// The column follows the table's width. The table's own frame also
    /// changes while AppKit applies new row heights, when the table must not
    /// be asked for heights again, so the column's width sets them.
    func tableViewColumnDidResize(_: Notification) {
        remeasureHeights()
    }

    func tableView(_: NSTableView, shouldSelectRow _: Int) -> Bool { false }

    func tableView(
        _ tableView: NSTableView,
        validateDrop info: NSDraggingInfo,
        proposedRow row: Int,
        proposedDropOperation _: NSTableView.DropOperation
    ) -> NSDragOperation {
        guard let payload = payload(of: info),
            let (drop, line) = drop(payload, before: row)
        else {
            hideLine()
            return []
        }
        tableView.setDropRow(line, dropOperation: .above)
        switch drop {
        case .reorder(let id, let place):
            if let dragged, let lane = layout.entries(of: id),
                gap(for: dragged.item.id, at: place, in: lane) != nil
            {
                showLine(before: line)
            }
            else {
                hideLine()
            }
            return .move
        case .insert:
            showLine(before: line)
            return .copy
        }
    }

    func tableView(
        _: NSTableView,
        acceptDrop info: NSDraggingInfo,
        row: Int,
        dropOperation _: NSTableView.DropOperation
    ) -> Bool {
        defer { hideLine() }
        guard let payload = payload(of: info),
            let (drop, _) = drop(payload, before: row)
        else { return false }
        switch (drop, payload) {
        case (.reorder(let id, let place), _):
            return commitReorder(id, at: place)
        case (.insert(let gap), .entry(_, _, let trackId)):
            actions?.onInsertTracks([trackId], gap)
            return true
        case (.insert(let gap), .tracks):
            take(tracksOf: info, into: gap)
            return true
        }
    }
}

extension QueueTableController: NSDraggingSource {
    nonisolated func draggingSession(
        _: NSDraggingSession,
        sourceOperationMaskFor _: NSDraggingContext
    ) -> NSDragOperation {
        [.move, .copy]
    }

    nonisolated func draggingSession(
        _: NSDraggingSession,
        endedAt _: NSPoint,
        operation _: NSDragOperation
    ) {
        MainActor.assumeIsolated {
            dragged = nil
            hideLine()
        }
    }
}
