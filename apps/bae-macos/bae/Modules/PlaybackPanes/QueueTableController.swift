import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import OSLog
import SwiftUI

private let logger = Logger.bae("QueueTable")

/// The entry of the drag that started in the table, until the drag ends.
private struct DraggedEntry {
    /// The entry as its row showed it when the drag started.
    let item: BridgeQueueEntry
    /// Its index in its lane, as the rows last had it.
    var index: Int
}

/// A reorder kept on screen until its write returns: the dragged entry shows
/// at index `to` of its lane, and not where the lane's rows have it.
private struct HeldReorder {
    let entry: DraggedEntry
    let to: Int
    let commit: Int
}

/// Owns the queue's table: it makes the rows from the lanes, applies a change
/// of them as the table's own row insertions, removals and moves, and takes
/// the drags that start in a row and the drops over the table.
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
    private var held: [BridgeQueueLane: HeldReorder] = [:]
    private var commits = 0
    private var dragged: DraggedEntry?
    /// Entries the person removed whose writes have not returned, which the
    /// rows leave out. An entry id never names a later row.
    private var removing: Set<String> = []
    private let insertLine = QueueInsertLine()
    private let measurer = QueueRowMeasurer()
    private let rowHover = QueueRowHover()

    override init() {
        super.init()
        table.dataSource = self
        table.delegate = self
        table.onDragEnd = { [weak self] in self?.hideLine() }
        table.onWidthChange = { [weak self] in self?.remeasureHeights() }
        scrollView.documentView = table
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

    /// The rows of `lane` as shown: with the entry of a held reorder where it
    /// was dropped, and without the entries the person removed.
    private func entryRows(of lane: QueueLane) -> [QueueTableRow] {
        let reorder = held[lane.id]
        let movedId = reorder?.entry.item.id
        var rows: [QueueTableRow] = []
        rows.reserveCapacity(lane.count)
        for source in 0..<lane.count {
            let id = lane.itemAt(source)?.id
            if let id, id == movedId { continue }
            rows.append(.entry(lane.id, source: source, id: id))
        }
        if let reorder {
            // A lane that has since lost entries shows it last.
            rows.insert(
                .entry(lane.id, source: reorder.entry.index, id: movedId),
                at: min(reorder.to, rows.count)
            )
        }
        rows.removeAll { row in
            row.entryId.map { removing.contains($0) } ?? false
        }
        return rows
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
    /// none. The row of the entry `moved` goes to its new place as the table's
    /// own move.
    private func reconcile(
        reloading: Bool = false,
        moving moved: String? = nil
    ) {
        let (new, newLayout) = makeRows()
        // An entry the rows did not show, unread or gone from its lane, has
        // no row to move: its row is inserted with the other changes.
        if let moved,
            let from = rows.firstIndex(where: { $0.entryId == moved }),
            let to = new.firstIndex(where: { $0.entryId == moved })
        {
            let row = rows.remove(at: from)
            rows.insert(row, at: to)
            table.moveRow(at: from, to: to)
        }
        let old = rows
        rows = new
        layout = newLayout
        followDraggedEntry()
        if reloading || table.window == nil {
            table.reloadData()
            return
        }
        let difference = new.difference(from: old) { $0.stands(for: $1) }
        guard !difference.isEmpty else {
            refreshVisibleRows()
            return
        }
        table.beginUpdates()
        // The table applies each removal to the rows as the earlier ones left
        // them, so the removals go from the last row to the first.
        for case .remove(let offset, let row, _) in difference.removals
            .reversed()
        {
            var gone = false
            if case .entry(_, _, let id?) = row { gone = removing.contains(id) }
            table.removeRows(
                at: [offset],
                withAnimation: gone ? [.slideUp, .effectFade] : []
            )
        }
        for case .insert(let offset, _, _) in difference.insertions {
            table.insertRows(at: [offset], withAnimation: [])
        }
        table.endUpdates()
        refreshVisibleRows()
    }

    /// Brings the dragged entry's index up to the rows, which playback may
    /// have moved under the drag. While the entry's row is unread, the last
    /// index stays.
    private func followDraggedEntry() {
        guard let id = dragged?.item.id else { return }
        for case .entry(_, let source, let shown) in rows where shown == id {
            dragged?.index = source
        }
    }

    /// Asks the heights of the measured rows again, which depend on the
    /// table's width: a heading wraps in a narrow table.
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
            }
            catch {
                actions.onWriteFailed(error)
            }
            self?.removeReturned(id)
        }
    }

    /// The write for the removal of `id` returned: the rows show what is
    /// stored, so an entry whose removal failed comes back.
    private func removeReturned(_ id: String) {
        removing.remove(id)
        reconcile()
    }
}

// MARK: - Row content

extension QueueTableController {
    private func rowView(
        for row: QueueTableRow,
        isHovered: @escaping () -> Bool = { false }
    ) -> AnyView {
        guard let content, let actions, let surroundings else {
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
                        source: source,
                        picksIn: lane.picksIn,
                        loadEpoch: lane.loadEpoch,
                        holdRow: lane.holdRow,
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

    /// The entry that `lane`'s row at `source` shows: the row of a held
    /// reorder shows the entry the reorder kept, which the lane may not have
    /// read.
    private func item(
        of lane: QueueLane,
        at source: Int,
        id: String?
    ) -> BridgeQueueEntry? {
        if let moved = held[lane.id]?.entry.item, moved.id == id {
            return moved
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
                source: source,
                item: lane.flatMap {
                    item(of: $0, at: source, id: entryId)
                },
                loadEpoch: lane?.loadEpoch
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
        let index = table.row(for: cell)
        guard rows.indices.contains(index),
            case .entry(let id, let source, let entryId?) = rows[index],
            let lane = lane(id), let item = lane.itemAt(source),
            // A lane can have new rows before the table takes them.
            item.id == entryId,
            held[id] == nil,
            // An entry whose removal has not returned is still in core's
            // lane but not in the rows, so the rows' places are not core's.
            removing.isEmpty
        else { return }
        dragged = DraggedEntry(item: item, index: source)
        let pasteboardItem = NSPasteboardItem()
        pasteboardItem.setString(
            QueuePayload.rowText(
                lane: id == .manual ? .manual : .context,
                entryId: entryId,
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
        var from: Int?
        if case .entry(_, let entryId, _) = payload,
            entryId == dragged?.item.id
        {
            from = dragged?.index
        }
        return layout.drop(payload, from: from, before: row)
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

    /// Keeps the dragged entry at index `to` of the `id` lane on screen and
    /// asks core to move it there; false when the table has no drag or actions
    /// for the drop, which is a bug.
    private func commitReorder(_ id: BridgeQueueLane, to: Int) -> Bool {
        guard let dragged, let actions else {
            reportDropBug("a reorder of the \(id) lane has no drag to move")
            return false
        }
        commits += 1
        let commit = commits
        held[id] = HeldReorder(entry: dragged, to: to, commit: commit)
        let entryId = dragged.item.id
        // The row moves to where it will stay: the table plays the move.
        reconcile(moving: entryId)
        UnansweredCommand.task(counting: surroundings?.commandCount) {
            [weak self] in
            do {
                try await actions.onReorder(entryId, id, UInt64(to))
            }
            catch {
                actions.onWriteFailed(error)
            }
            self?.reorderReturned(id, commit: commit)
        }
        return true
    }

    /// The write for `commit` returned: the lane shows what is stored, so a
    /// move that failed never stays on screen. When a later drop has replaced
    /// this commit, this does nothing.
    private func reorderReturned(_ id: BridgeQueueLane, commit: Int) {
        guard held[id]?.commit == commit else { return }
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
                width: tableView.bounds.width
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
        case .stay:
            hideLine()
            return .move
        case .reorder:
            showLine(before: line)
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
        case (.stay, _):
            return false
        case (.reorder(let id, let to), _):
            return commitReorder(id, to: to)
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
