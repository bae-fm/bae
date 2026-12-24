import AppKit
import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import MacServices
import OSLog

private let logger = Logger.bae("StorageTableSelection")

// MARK: - Selection

/// The Storage Manager keeps its selection as release ids in the view, and
/// each row in view draws its highlight from them. The table's own index
/// selection only proposes rows, and the coordinator reads each proposal as
/// a change to the kept ids. To select a range with Shift, or to select
/// all, the coordinator asks core, which reads every release between two
/// releases, or every release the list shows, loaded or not. The arrow keys
/// move from the release picked last to the one core says, loaded or not.
extension MacTable.Coordinator {
    func tableView(
        _: NSTableView,
        selectionIndexesForProposedSelection proposed: IndexSet
    ) -> IndexSet {
        // A highlight the coordinator sets is no person's change.
        guard !applyingSelection else { return proposed }
        // A proposal that no mouse or key press made carries no modifier
        // keys.
        let event = table.handlingEvent
        let target = event.flatMap { table.pressedRow($0) }
        let proposedIds = ids(at: proposed)
        // A proposal of rows still loading selects nothing, and `ids(at:)`
        // logs the rows.
        guard proposed.isEmpty || !proposedIds.isEmpty else {
            return table.selectedRowIndexes
        }
        let current = table.selectedRowIndexes
        let pressed = target.flatMap { list.row(at: $0)?.id }
        switch SelectionGesture(event?.modifierFlags ?? []) {
        case .replace:
            select { $0.replace(with: proposedIds, pressed: pressed) }
        case .toggle:
            let add = ids(at: proposed.subtracting(current))
            let remove = ids(at: current.subtracting(proposed))
            select {
                $0.toggle(adding: add, removing: remove, pressed: pressed)
            }
        case .extend:
            let kept = selection.wrappedValue
            // With no release picked and none selected there is none to
            // extend from, yet AppKit proposes the rows from the top.
            if kept.picked == nil, kept.ids.isEmpty, let pressed {
                select { $0.select(pressed) }
            }
            else {
                extend(proposed: proposed, current: current, target: target)
            }
        }
        return highlightedRows(selection.wrappedValue.ids)
    }

    /// A Shift gesture: the rows it proposes show selected at once, and
    /// core reads every release from the anchor to the row it reaches,
    /// loaded or not, and the coordinator adds them to the kept ids. A
    /// gesture that only shrinks the range takes out the rows it drops.
    private func extend(proposed: IndexSet, current: IndexSet, target: Int?) {
        let added = proposed.subtracting(current)
        guard let first = added.first, let last = added.last else {
            let remove = ids(at: current.subtracting(proposed))
            let pressed = target.flatMap { list.row(at: $0)?.id }
            select { $0.shrink(removing: remove, pressed: pressed) }
            return
        }
        let end = target ?? (last > (current.last ?? -1) ? last : first)
        guard let to = list.row(at: end)?.id else {
            logger.debug(
                "A Shift gesture to row \(end) selects nothing: the row is still loading"
            )
            return
        }
        let from = selection.wrappedValue.picked?.anchor ?? to
        let proposedIds = ids(at: proposed)
        select { $0.extend(adding: proposedIds, to: to) }
        selectionRead.replace(counting: commandCount) {
            [weak self, storageManagerStore] in
            guard
                let run = await storageManagerStore.idsBetween(
                    from: from,
                    to: to
                ),
                !Task.isCancelled, let self
            else { return }
            self.selection.wrappedValue.add(run)
        }
    }

    /// Select every release the list shows, loaded or not: core's ids, not
    /// the table's Select All, which knows only the rows it has loaded.
    func selectAllShown() {
        keyStep.drop()
        selectionRead.replace(counting: commandCount) {
            [weak self, storageManagerStore] in
            guard let ids = await storageManagerStore.allIds(),
                !Task.isCancelled, let self
            else { return }
            self.selection.wrappedValue.selectAll(ids)
        }
    }

    /// Move the selection as the arrow `press` says, and show the row it
    /// picks.
    func pressArrow(_ press: ArrowPress) {
        keyStep.press(press) { [weak self] press in
            await self?.moveSelection(press) ?? false
        }
    }

    /// Core says which release `press` picks, and with Shift which releases
    /// lie between the release picked last without Shift and it and which
    /// release the press leaves. Returns whether the selection moved: not
    /// when core answers no release, the read fails, or the press is dropped.
    private func moveSelection(_ press: ArrowPress) async -> Bool {
        let kept = selection.wrappedValue
        let from = kept.picked.map { [$0.cursor] } ?? kept.ids.sorted()
        let top = table.rows(in: table.visibleRect).location
        let picked: BridgeStorageListRelease
        if press.extend {
            guard
                let extended = await storageManagerStore.extendBeside(
                    from,
                    anchor: kept.picked?.anchor,
                    top: top,
                    upward: !press.down
                ),
                !Task.isCancelled
            else { return false }
            select { $0.apply(extended) }
            picked = extended.release
        }
        else {
            guard
                let release = await storageManagerStore.releaseBeside(
                    from,
                    top: top,
                    upward: !press.down
                ),
                !Task.isCancelled
            else { return false }
            select { $0.select(release.releaseId) }
            picked = release
        }
        // The page holds the scroll starts live as long as their rows show,
        // so they are no part of the press's command.
        UnansweredCommand.apart {
            table.scrollRowToVisible(Int(picked.position))
        }
        return true
    }

    /// Make the change a gesture makes to the selection. A read of core's
    /// ids that an earlier gesture started would add to it when it answers,
    /// so the coordinator cancels it.
    func select(_ change: (inout StorageListSelection) -> Void) {
        cancelSelectionRead()
        change(&selection.wrappedValue)
    }

    /// Cancel the read of core's ids that a Shift gesture or Select All
    /// started, if it has not answered.
    func cancelSelectionRead() {
        selectionRead.cancel()
    }

    /// Highlight the rows in view whose releases `kept` names, each from the
    /// row it draws. The coordinator sets `applyingSelection` meanwhile, so
    /// the delegate call that follows does not read the highlight as the
    /// person's change.
    func applySelection(_ kept: Set<String>) {
        let rows = highlightedRows(kept)
        guard rows != table.selectedRowIndexes else { return }
        applyingSelection = true
        table.selectRowIndexes(rows, byExtendingSelection: false)
        applyingSelection = false
    }

    /// The releases of the rows the table draws at `rows`. A row still
    /// loading names no release, and the coordinator logs it.
    private func ids(at rows: IndexSet) -> Set<String> {
        var ids = Set<String>()
        var loading: [Int] = []
        for row in rows {
            if let id = list.row(at: row)?.id {
                ids.insert(id)
            }
            else {
                loading.append(row)
            }
        }
        if !loading.isEmpty {
            logger.debug(
                "The selection skips rows \(loading), which are still loading"
            )
        }
        return ids
    }

    /// The rows in view whose releases `kept` names.
    private func highlightedRows(_ kept: Set<String>) -> IndexSet {
        var rows = IndexSet()
        guard !kept.isEmpty else { return rows }
        let range = table.rows(in: table.visibleRect)
        for row in range.location..<(range.location + range.length)
        where row < rootCount {
            if let id = list.row(at: row)?.id, kept.contains(id) {
                rows.insert(row)
            }
        }
        return rows
    }
}
