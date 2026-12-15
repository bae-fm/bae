import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import OSLog
import SwiftUI

private let logger = Logger.bae("QueueTable")

/// A reorder kept on screen until its write returns.
private struct HeldReorder {
    let move: QueueRowMove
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
    private var rowHover = QueueRowHover()
    private var bugReporter: (any BridgeBugReporter)?
    private var install: (AnyView) -> AnyView = { $0 }
    private var hostGeneration = 0
    /// The heights measured for headings and notices, by what they show and
    /// the table's width.
    private var measured: [MeasuredKey: CGFloat] = [:]

    private struct MeasuredKey: Hashable {
        let shown: QueueRowShown
        let width: Int
    }
    private var hosted: HostedEnvironment?
    private(set) var rows: [QueueTableRow] = []
    private var layout = QueueTableLayout(
        manualStart: 1,
        manualCount: 0,
        context: nil
    )
    /// Reorders whose writes have not returned, which the rows show as made.
    private var held: [BridgeQueueLane: HeldReorder] = [:]
    private var commits = 0
    /// Entries the person removed whose writes have not returned, which the
    /// rows leave out. An entry id never names a later row.
    private var removing: Set<String> = []
    private let line = QueueRowHostingView(rootView: AnyView(EmptyView()))
    private let measurer = NSHostingController(rootView: AnyView(EmptyView()))

    override init() {
        super.init()
        let column = NSTableColumn(
            identifier: NSUserInterfaceItemIdentifier("queue")
        )
        column.resizingMask = .autoresizingMask
        column.minWidth = 10
        table.addTableColumn(column)
        table.headerView = nil
        table.style = .plain
        table.backgroundColor = .clear
        table.intercellSpacing = .zero
        table.selectionHighlightStyle = .none
        table.allowsTypeSelect = false
        table.focusRingType = .none
        table.columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        table.draggingDestinationFeedbackStyle = .none
        table.registerForDraggedTypes([
            .queueEntry, .string,
            NSPasteboard.PasteboardType("public.plain-text"),
        ])
        table.dataSource = self
        table.delegate = self
        table.onDragEnd = { [weak self] in self?.hideLine() }

        scrollView.documentView = table
        scrollView.drawsBackground = false
        // No scroller: it only flashed as the pane animated in.
        scrollView.hasVerticalScroller = false
        scrollView.hasHorizontalScroller = false
        scrollView.automaticallyAdjustsContentInsets = false
        scrollView.contentInsets = NSEdgeInsets(
            top: 0,
            left: 0,
            bottom: ThemeSpace.related,
            right: 0
        )

        line.sizingOptions = []
        line.safeAreaRegions = []
        line.rootView = AnyView(MacQueueInsertLine())
        line.isHidden = true
        table.addSubview(line)
    }

    /// Takes the lanes and what the person can do with them, and brings the
    /// table to show them.
    func update(
        content: QueueTableContent,
        actions: QueueTableActions,
        rowHover: QueueRowHover,
        bugReporter: any BridgeBugReporter,
        fit: @escaping @MainActor (CGFloat) -> Void,
        hosted: HostedEnvironment,
        install: @escaping (AnyView) -> AnyView
    ) {
        let first = self.content == nil
        self.content = content
        self.actions = actions
        self.rowHover = rowHover
        self.bugReporter = bugReporter
        self.install = install
        if !hosted.installsTheSame(as: self.hosted) {
            hostGeneration += 1
        }
        self.hosted = hosted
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

    /// The rows of `lane` as shown: in the order of a held reorder, without
    /// the entries the person removed.
    private func entryRows(of lane: QueueLane) -> [QueueTableRow] {
        let move = held[lane.id].map(\.move)
            .flatMap {
                $0.count == lane.count ? $0 : nil
            }
        var rows: [QueueTableRow] = []
        rows.reserveCapacity(lane.count)
        for slot in 0..<lane.count {
            let source = move?.source(at: slot) ?? slot
            let id = lane.itemAt(source)?.id
            if let id, removing.contains(id) { continue }
            rows.append(.entry(lane.id, source: source, id: id))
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
    /// none.
    private func reconcile(reloading: Bool = false) {
        let (new, newLayout) = makeRows()
        let old = rows
        rows = new
        layout = newLayout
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

    private func rowView(for row: QueueTableRow) -> AnyView {
        guard let content, let actions else { return AnyView(EmptyView()) }
        switch row {
        case .header(let id):
            guard let lane = lane(id) else { return missingLane(id, of: row) }
            return install(AnyView(QueueLaneHeader(lane: lane)))
        case .entry(let id, let source, _):
            guard let lane = lane(id) else { return missingLane(id, of: row) }
            return install(
                AnyView(
                    QueueEntryRowView(
                        item: lane.itemAt(source),
                        source: source,
                        picksIn: lane.picksIn,
                        loadEpoch: lane.loadEpoch,
                        holdRow: lane.holdRow,
                        rowHover: rowHover,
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
            return install(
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
            to: bugReporter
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
        case .entry(let id, let source, _):
            let lane = self.lane(id)
            content = .entry(
                lane: id,
                source: source,
                item: lane?.itemAt(source),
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
            cell.host.rootView = rowView(for: row)
        }
        cell.host.beginsDrag = { [weak self, weak cell] event in
            guard let self, let cell else { return }
            beginDrag(from: cell, event: event)
        }
        return changed
    }

    /// Removes the entry from the rows at once, with the table's removal
    /// animation, and asks core to remove it.
    private func remove(_ id: String) {
        guard let actions else {
            logger.reportBug(
                operation: "remove a queue entry",
                detail: "the queue's table has no actions to remove \(id)",
                to: bugReporter
            )
            return
        }
        removing.insert(id)
        reconcile()
        Task { @MainActor [weak self] in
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

    // MARK: - Dragging

    /// The drag of the row `cell` shows, which moves it within its lane or
    /// puts its track in the manual lane.
    private func beginDrag(from cell: QueueRowCell, event: NSEvent) {
        let index = table.row(for: cell)
        guard rows.indices.contains(index),
            case .entry(let id, let source, let entryId?) = rows[index],
            let lane = lane(id), let item = lane.itemAt(source),
            held[id] == nil,
            // An entry whose removal has not returned is still in core's
            // lane but not in the rows, so the rows' places are not core's.
            entryRows(of: lane).count == lane.count
        else { return }
        let start = id == .manual ? layout.manualStart : layout.context?.start
        guard let start else { return }
        let pasteboardItem = NSPasteboardItem()
        pasteboardItem.setString(
            [
                id == .manual ? "manual" : "context", entryId,
                item.track.trackId, String(index - start),
            ]
            .joined(separator: "\n"),
            forType: .queueEntry
        )
        let dragging = NSDraggingItem(pasteboardWriter: pasteboardItem)
        dragging.setDraggingFrame(cell.frame, contents: snapshot(of: cell))
        rowHover.clear()
        table.beginDraggingSession(with: [dragging], event: event, source: self)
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
        let pasteboard = info.draggingPasteboard
        if let text = pasteboard.string(forType: .queueEntry) {
            let parts = text.components(separatedBy: "\n")
            guard parts.count == 4, let from = Int(parts[3]) else {
                reportDropBug(
                    "a queue row's drag carries \(parts.count) fields"
                )
                return nil
            }
            let lane: BridgeQueueLane
            switch parts[0] {
            case "manual": lane = .manual
            case "context": lane = .context
            default:
                reportDropBug("a queue row's drag names the lane \(parts[0])")
                return nil
            }
            return .entry(
                lane: lane,
                entryId: parts[1],
                trackId: parts[2],
                from: from
            )
        }
        let types = pasteboard.types ?? []
        guard types.contains(.string) else { return nil }
        return .tracks
    }

    private func reportDropBug(_ detail: String) {
        logger.reportBug(
            operation: "take a drop",
            detail: detail,
            to: bugReporter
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
        line.frame = NSRect(
            x: 0,
            y: y - 1,
            width: table.bounds.width,
            height: 2
        )
        line.isHidden = false
    }

    func hideLine() {
        line.isHidden = true
    }

    /// Keeps `move` on screen and asks core to make it; false when the drop
    /// names a lane the table lacks, which is a bug.
    private func commitReorder(
        _ entryId: String,
        _ move: QueueRowMove,
        _ id: BridgeQueueLane
    ) -> Bool {
        guard
            let start = id == .manual
                ? layout.manualStart : layout.context?.start,
            let actions
        else {
            reportDropBug("a reorder of the \(id) lane has no rows to move")
            return false
        }
        commits += 1
        let commit = commits
        held[id] = HeldReorder(move: move, commit: commit)
        // The row moves to where it will stay: the table plays the move.
        let (new, newLayout) = makeRows()
        rows = new
        layout = newLayout
        table.moveRow(at: start + move.from, to: start + move.to)
        refreshVisibleRows()
        Task { @MainActor [weak self] in
            do {
                try await actions.onReorder(entryId, id, UInt64(move.to))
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
            let key = MeasuredKey(
                shown: shown(rows[row]),
                width: Int(tableView.bounds.width)
            )
            if let height = measured[key] { return height }
            measurer.rootView = rowView(for: rows[row])
            let height =
                measurer.sizeThatFits(
                    in: CGSize(
                        width: max(tableView.bounds.width, 1),
                        height: .greatestFiniteMagnitude
                    )
                )
                .height
            measured[key] = height
            return height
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
            let (drop, line) = layout.drop(payload, before: row)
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
            let (drop, _) = layout.drop(payload, before: row)
        else { return false }
        switch (drop, payload) {
        case (.stay, _):
            return false
        case (.reorder(let id, let entryId, let move), _):
            return commitReorder(entryId, move, id)
        case (.insert(let gap), .entry(_, _, let trackId, _)):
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
        MainActor.assumeIsolated { hideLine() }
    }
}
