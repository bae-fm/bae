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

/// A drop whose write has not returned: its lane's rows as the drop left them,
/// without the entries removed since, which the table shows until then.
private struct HeldMove {
    /// The rows' entries by id: those the lane had read at the drop, and the
    /// dragged one.
    let entries: [String: BridgeQueueEntry]
    var rows: [QueueTableRow]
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
    private var surroundings: QueueTableSurroundings?
    private var hostGeneration = 0
    private(set) var rows: [QueueTableRow] = []
    private var layout = QueueTableLayout(
        manualStart: 1,
        manualCount: 0,
        context: nil
    )
    /// Reorders whose writes have not returned, which the rows show as made.
    private var held: [BridgeQueueLane: HeldMove] = [:]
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
        inside surroundings: QueueTableSurroundings
    ) {
        let first = self.content == nil
        // The holds read around rows of the list they were taken on.
        if content.context?.loadEpoch != self.content?.context?.loadEpoch {
            releasePages()
        }
        self.content = content
        self.actions = actions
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
        let rows: [QueueTableRow]
        if let move = held[lane.id] {
            rows = move.rows
        }
        else {
            rows = (0..<lane.count)
                .map {
                    .entry(lane.id, source: $0, id: lane.itemAt($0)?.id)
                }
        }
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
    /// row.
    private func reconcile(reloading: Bool = false, dropped: Bool = false) {
        defer { holdRowsInView() }
        let (new, newLayout) = makeRows()
        let old = rows
        let oldLayout = layout
        rows = new
        layout = newLayout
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
        guard !difference.isEmpty else {
            refreshVisibleRows()
            return
        }
        keepingTopRow(through: difference, dropped: dropped) {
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

    /// Makes `change` to the table's rows, which `difference` describes, and
    /// keeps the rows on screen where they were as rows come or go above
    /// them. The row kept is the top one, or, when the change takes it, the
    /// nearest one above it that stays, so that the rows under it close up as
    /// they do further down. A row the person dropped lands on screen, so a
    /// drop keeps the row above the top one, and a row dropped at the top
    /// shows there; a drop that moves the row above the top one keeps the top
    /// one. The table at its top stays there, so that rows that come above the
    /// first one show.
    private func keepingTopRow(
        through difference: CollectionDifference<QueueTableRow>,
        dropped: Bool,
        _ change: () -> Void
    ) {
        let top = scrollView.contentView.bounds.minY
        var first = -1
        if top > 0 {
            first = table.row(at: NSPoint(x: 0, y: top))
            if dropped, difference.offset(after: first - 1) != nil {
                first -= 1
            }
        }
        let kept = stride(from: first, through: 0, by: -1).lazy
            .compactMap { old in
                difference.offset(after: old).map { (old: old, new: $0) }
            }
            .first
        guard let kept, difference.appliesAtOnce(keeping: kept) else {
            change()
            return
        }
        let offset = table.rect(ofRow: kept.old).minY - top
        // The rows on screen do not move, so nothing is left to animate.
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0
            change()
            scrollView.scrollVertically(
                to: table.rect(ofRow: kept.new).minY - offset
            )
        }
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

// MARK: - Page holds

extension QueueTableController {
    /// A scroll or a resize brings other rows into view.
    @objc
    private func clipViewMoved() {
        holdRowsInView()
    }

    /// Each context row in view holds its place in the lane's list, which has
    /// the list read the rows around it; a row leaving the view lets its hold
    /// go. The table holds the places, not the rows' views, so a row whose
    /// place changes and whose content doesn't runs no body.
    private func holdRowsInView() {
        guard let holdRow = content?.context?.holdRow else {
            releasePages()
            return
        }
        let range = table.rows(in: table.visibleRect)
        let places = (range.location..<NSMaxRange(range))
            .compactMap { index -> Int? in
                guard rows.indices.contains(index),
                    case .entry(.context, let source, _) = rows[index]
                else { return nil }
                return source
            }
        rowHolds.hold(Set(places)) { place in
            Task { await holdRow(place) }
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
        case .entry(let id, let source, let entryId):
            guard let lane = lane(id) else { return missingLane(id, of: row) }
            return surroundings.install(
                AnyView(
                    QueueEntryRowView(
                        item: item(of: lane, at: source, id: entryId),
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

    /// The entry that `lane`'s row at `source` shows. A held reorder's rows
    /// show the drop's entries, whatever the lane has at `source` since, and a
    /// row the lane had not read by then stays a placeholder.
    private func item(
        of lane: QueueLane,
        at source: Int,
        id: String?
    ) -> BridgeQueueEntry? {
        if let move = held[lane.id] {
            return id.flatMap { move.entries[$0] }
        }
        return lane.itemAt(source)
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
        case .entry(let id, let source, let entryId):
            let lane = self.lane(id)
            content = .entry(
                lane: id,
                item: lane.flatMap {
                    item(of: $0, at: source, id: entryId)
                }
            )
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
        hold(dragged, at: place, in: lane)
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
        var entries = readEntries(of: id)
        entries[dragged.item.id] = dragged.item
        if let index = dragged.index,
            rows[lane.start + index].entryId == dragged.item.id,
            case .entry(_, let source, _) = rows[lane.start + index]
        {
            let to = place > index ? place - 1 : place
            let row = QueueTableRow.entry(
                id,
                source: source,
                id: dragged.item.id
            )
            let move = [
                CollectionDifference<QueueTableRow>.Change
                    .remove(
                        offset: lane.start + index,
                        element: rows[lane.start + index],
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
            held[id] = HeldMove(entries: entries, rows: Array(rows[range]))
            // The row moves to where it will stay: the table plays the move.
            keepingTopRow(through: difference, dropped: true) {
                table.moveRow(at: lane.start + index, to: lane.start + to)
            }
            refreshVisibleRows()
            holdRowsInView()
        }
        else {
            var moved = rows[range]
                .filter { $0.entryId != dragged.item.id }
            let at = rows[range].prefix(place)
                .count { $0.entryId != dragged.item.id }
            moved.insert(
                .entry(id, source: at, id: dragged.item.id),
                at: at
            )
            held[id] = HeldMove(entries: entries, rows: moved)
            reconcile(dropped: true)
        }
    }

    /// The entries the `id` lane has read, by id.
    private func readEntries(
        of id: BridgeQueueLane
    ) -> [String: BridgeQueueEntry] {
        guard let lane = lane(id) else { return [:] }
        let read = (0..<lane.count).compactMap { lane.itemAt($0) }
        return Dictionary(uniqueKeysWithValues: read.map { ($0.id, $0) })
    }

    /// The write of the drop that holds `id`'s rows returned: the lane shows
    /// what is stored, so a move that failed never stays on screen.
    private func reorderReturned(_ id: BridgeQueueLane) {
        held[id] = nil
        reconcile()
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

extension CollectionDifference {
    /// Whether the table makes the change with no animation, keeping the row
    /// at `kept.old`, which the change puts at `kept.new`, where it is on
    /// screen. A row whose index stays has as many rows above it as before, so
    /// the table has nothing to scroll and plays the change. A change of rows
    /// all above that row is the exception: it is off screen, and playing it
    /// shifts the rows on screen.
    fileprivate func appliesAtOnce(keeping kept: (old: Int, new: Int)) -> Bool {
        kept.old != kept.new
            || allSatisfy { change in
                switch change {
                case .remove(let at, _, _), .insert(let at, _, _):
                    at < kept.old
                }
            }
    }

    /// Where the element at `offset` of the collection the difference starts
    /// from is once changed; nil when the difference removes it.
    fileprivate func offset(after offset: Int) -> Int? {
        var moved = offset
        for case .remove(let at, _, _) in removals {
            if at == offset { return nil }
            if at < offset { moved -= 1 }
        }
        // The insertions come from the first element to the last.
        for case .insert(let at, _, _) in insertions where at <= moved {
            moved += 1
        }
        return moved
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
