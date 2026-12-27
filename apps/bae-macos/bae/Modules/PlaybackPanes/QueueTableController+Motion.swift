import AppKit
import BaeKit
import BaeKitViews

/// The rows that the table shows, or showed before a change.
struct QueueDrawnRows {
    let rows: [QueueTableRow]
    let layout: QueueTableLayout
    /// The play that filled the rows of what's playing from.
    let play: Int64?
}

/// How a change of the table's rows reaches the screen.
extension QueueTableController {
    /// Has the table show its rows, which `difference` makes from those of
    /// `old` that it shows now, with the row `kept`, at its index before and
    /// after, where it is on screen. Each other row on screen moves from where
    /// it stood on a spring, as core's motion model says, and the entry
    /// `dropped` shows over the others meanwhile.
    ///
    /// The table removes and inserts the rows of `difference`, or, given
    /// `move`, moves that one row, which keeps the row's view and so runs no
    /// body.
    func apply(
        _ difference: CollectionDifference<QueueTableRow>,
        from old: QueueDrawnRows,
        moving move: (from: Int, to: Int)? = nil,
        keeping kept: (old: Int, new: Int)?,
        dropped: String? = nil
    ) {
        let offset = scrollView.contentView.bounds.minY
        let new = drawn
        let newHeight = { [self] (row: Int) in
            tableView(table, heightOfRow: row)
        }
        let newTop = { (row: Int) in
            (0..<row).reduce(0) { $0 + newHeight($1) }
        }
        // The kept row's index after the change, and where it is below the
        // view's top.
        let keeping = kept.map {
            (row: $0.new, below: table.rect(ofRow: $0.old).minY - offset)
        }
        var target = keeping.map { newTop($0.row) - $0.below } ?? offset
        // The table stops at its content's end.
        let end =
            newTop(new.rows.count) + scrollView.contentInsets.bottom
            - scrollView.contentView.bounds.height
        target = min(target, max(end, 0))
        let (change, now) = queueChange(
            from: old,
            offset: offset,
            to: target,
            height: newHeight
        )
        var leaving: [QueueRowPicture] = []
        switch change {
        case .sameRows: break
        case .atOnce: motion.end()
        case .moves(let moves):
            leaving = moves.leaving.map { picture(ofRow: Int($0.index), old) }
        }
        motion.whileTableChanges {
            show(difference, moving: move, keeping: keeping)
            // Once scrolled, so that the rows that came into view show too.
            refreshVisibleRows()
        }
        switch change {
        case .sameRows: motion.reattach()
        case .atOnce: break
        case .moves(let moves):
            motion.move(
                QueueMotionChange(
                    motion: moves,
                    leaving: leaving,
                    now: now,
                    rows: rows,
                    offsetBefore: offset,
                    dropped: dropped.flatMap { id in
                        rows.firstIndex { $0.entryId == id }
                    }
                ),
                bugReporter: bugReporter
            )
        }
    }

    /// What core's model says the change from `old`, scrolled to `offset`, to
    /// the rows of the table, scrolled to `target` and as tall as `height`
    /// says, does, with the index after it of each row on its way or leaving
    /// that the queue still has, by its index before.
    private func queueChange(
        from old: QueueDrawnRows,
        offset: CGFloat,
        to target: CGFloat,
        height: (Int) -> CGFloat
    ) -> (BridgeQueueChange, now: [Int: Int]) {
        guard !reducesMotion else { return (.atOnce, [:]) }
        // The model reads both tables before AppKit changes a row, so no layout
        // pass records anything for a later one.
        let before = description(of: old, offset: offset) {
            table.rect(ofRow: $0).height
        }
        let after = description(of: drawn, offset: target, height: height)
        let change = bridgeQueueMotion(before: before, after: after)
        guard case .moves(let moves) = change else { return (change, [:]) }
        let asked = Array(
            Set(motion.indices + moves.leaving.map { Int($0.index) })
        )
        let found = bridgeQueueRowsAfter(
            before: before,
            after: after,
            rows: asked.map { UInt32($0) }
        )
        let now = Dictionary(
            uniqueKeysWithValues: zip(asked, found)
                .compactMap { was, at in at.map { (was, Int($0)) } }
        )
        return (change, now)
    }

    /// Has the table remove and insert the rows of `difference`, or move the
    /// row of `move`, with no animation, and scroll so that the row of `kept`
    /// stays that far below the view's top.
    private func show(
        _ difference: CollectionDifference<QueueTableRow>,
        moving move: (from: Int, to: Int)?,
        keeping kept: (row: Int, below: CGFloat)?
    ) {
        NSAnimationContext.runAnimationGroup { context in
            context.duration = 0
            if let move {
                table.moveRow(at: move.from, to: move.to)
            }
            else {
                table.beginUpdates()
                // The table applies each removal to the rows as the earlier
                // ones left them, so the removals go from the last row to the
                // first.
                for case .remove(let offset, _, _) in difference.removals
                    .reversed()
                {
                    table.removeRows(at: [offset], withAnimation: [])
                }
                for case .insert(let offset, _, _) in difference.insertions {
                    table.insertRows(at: [offset], withAnimation: [])
                }
                table.endUpdates()
            }
            remeasureHeights()
            // The table's own place of the row, which it has to be asked for
            // here: asked for later, the rows move there with AppKit's
            // animation.
            if let kept {
                scrollView.scrollVertically(
                    to: table.rect(ofRow: kept.row).minY - kept.below
                )
            }
        }
    }

    /// A picture of the row at `index` of `old`, as the table draws it now.
    private func picture(
        ofRow index: Int,
        _ old: QueueDrawnRows
    ) -> QueueRowPicture {
        guard
            let cell = table.view(
                atColumn: 0,
                row: index,
                makeIfNecessary: true
            )
        else { preconditionFailure("the table makes a view of its row") }
        return QueueRowPicture(
            of: snapshot(of: cell),
            frame: table.rect(ofRow: index),
            row: old.rows[index]
        )
    }

    /// `drawn` as core's motion model reads it, scrolled to `offset`, with
    /// rows as tall as `height` says.
    func description(
        of drawn: QueueDrawnRows,
        offset: CGFloat,
        height: (Int) -> CGFloat
    ) -> BridgeQueueTable {
        let layout = drawn.layout
        let rowHeight = Double(QueueRowMetrics.height)
        func read(_ start: Int, _ count: Int) -> [BridgeQueueReadEntry] {
            (0..<count)
                .compactMap { place in
                    drawn.rows[start + place].entryId
                        .map {
                            BridgeQueueReadEntry(
                                place: UInt32(place),
                                entryId: $0
                            )
                        }
                }
        }
        var parts: [BridgeQueuePart] = []
        if layout.manualStart > 0 {
            parts.append(.heading(lane: .manual, height: Double(height(0))))
        }
        parts.append(
            .upNext(
                count: UInt32(layout.manualCount),
                rowHeight: rowHeight,
                read: read(layout.manualStart, layout.manualCount)
            )
        )
        if let context = layout.context {
            parts.append(
                .heading(
                    lane: .context,
                    height: Double(height(context.start - 1))
                )
            )
            parts.append(
                .upcoming(
                    play: drawn.play,
                    count: UInt32(context.count),
                    rowHeight: rowHeight,
                    read: read(context.start, context.count)
                )
            )
            let failure = context.start + context.count
            if failure < drawn.rows.count {
                parts.append(.failure(height: Double(height(failure))))
            }
        }
        return BridgeQueueTable(
            offset: Double(offset),
            viewHeight: Double(scrollView.contentView.bounds.height),
            spaceAfter: Double(scrollView.contentInsets.bottom),
            parts: parts
        )
    }
}
