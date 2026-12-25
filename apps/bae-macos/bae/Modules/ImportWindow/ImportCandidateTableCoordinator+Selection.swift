import AppKit
import BaeKit
import BaeKitStore
import MacServices
import OSLog

private let logger = Logger.bae("ImportCandidateTable")

// MARK: - Selection

/// The screen keeps the selection as the keys of the rows the person
/// selected, and each row the table draws takes its highlight from them. The
/// table's own selection handling only proposes rows, and the coordinator
/// reads each proposal of a click as the change it makes to the kept keys.
/// While the table handles a key press, its proposals change no key, and the
/// rows the press leaves selected do. A Shift-click and Select All take their
/// keys from core, which reads every row between two rows, or every row the
/// list shows, loaded or not. The arrow keys move from the release picked last
/// to the one core says, loaded or not.
extension ImportCandidateTableCoordinator {
    func tableView(
        _ tableView: NSTableView,
        selectionIndexesForProposedSelection proposed: IndexSet
    ) -> IndexSet {
        let table = tableView as? ImportCandidateTableView
        // With no press being handled, no keys are held.
        let event = table?.handlingEvent
        // Typing a row's first letters asks here whether each row it reads
        // can be selected, so a proposal under a key press is a question.
        if event?.type == .keyDown {
            return proposed.filteredIndexSet {
                seenItem(at: $0)?.selectionKey != nil
            }
        }
        let request = ImportListSelectionRequest(
            proposed: proposed,
            current: tableView.selectedRowIndexes,
            gesture: SelectionGesture(event?.modifierFlags ?? []),
            target: event.flatMap { table?.pressedRow($0) },
            picked: listSlot.selection.picked,
            key: { [self] in clickedKey(at: $0) }
        )
        guard make(request) else {
            logger.debug(
                "The proposal of rows \(Array(proposed)) leaves the selection as it was: it names no change to the keys, as one that lands on a group header or a row still loading names none"
            )
            return tableView.selectedRowIndexes
        }
        return rows(selecting: listSlot.selection.keys)
    }

    /// A key press left the table selecting other rows than `before`, as
    /// typing a row's first letters does: they replace the selection, with
    /// Shift held or not.
    func selectTyped(replacing before: IndexSet) {
        guard let tableView else { return }
        let request = ImportListSelectionRequest(
            proposed: tableView.selectedRowIndexes,
            current: before,
            gesture: .replace,
            target: nil,
            picked: listSlot.selection.picked,
            key: { [self] in seenItem(at: $0)?.selectionKey }
        )
        if !make(request) {
            logger.debug(
                "The rows \(Array(tableView.selectedRowIndexes)) a key press selected leave the selection as it was: they name no release"
            )
        }
    }

    /// The key a click reads at `row`: the one the person sees there, and for
    /// a row the table has no view for, the one it highlighted the row for,
    /// since the list can have another release at that position by then.
    private func clickedKey(at row: Int) -> Data? {
        guard
            tableView?.view(atColumn: 0, row: row, makeIfNecessary: false)
                != nil
        else { return highlightedKeys[row] }
        return seenItem(at: row)?.selectionKey
    }

    /// Make the change `request` asks of the kept keys, as the person's, and
    /// whether it asked one.
    private func make(_ request: ImportListSelectionRequest) -> Bool {
        guard case .change(let edit, let pick) = request.answer else {
            return false
        }
        endPendingPlace()
        onPersonActed()
        listSlot.editSelection(edit, pick: pick)
        return true
    }

    /// Select every row the list shows, loaded or not: core's keys, not the
    /// table's Select All, which knows only the rows it has loaded.
    func selectAllShown() {
        keyStep.drop()
        onPersonActed()
        listSlot.selection.selectAll()
    }

    /// Move the selection as the arrow `press` says, and show the row it
    /// picks.
    func pressArrow(_ press: ArrowPress) {
        keyStep.press(press) { [weak self] press in
            guard let self, let top = topRow,
                let release = await listSlot.selection.press(press, top: top)
            else { return false }
            // The page holds this starts live as long as their rows show, so
            // they are no part of the press's command.
            UnansweredCommand.apart {
                loadCurrentRows()
                endPendingPlace()
                onPersonActed()
                showBelowPinnedHeader(Int(release.position))
            }
            return true
        }
    }

    /// Highlight the loaded rows `keys` names, and no other.
    func highlight(_ keys: Set<Data>) {
        guard let tableView else { return }
        let rows = rows(selecting: keys)
        guard rows != tableView.selectedRowIndexes else { return }
        tableView.selectRowIndexes(rows, byExtendingSelection: false)
    }

    /// The positions of the loaded rows whose candidates `keys` names, for
    /// the table to highlight, keeping each one's key.
    private func rows(selecting keys: Set<Data>) -> IndexSet {
        highlightedKeys = [:]
        guard !keys.isEmpty else { return [] }
        for (position, _) in list.loadedEntries where position < rowCount {
            guard let key = list.row(at: position)?.selectionKey,
                keys.contains(key)
            else { continue }
            highlightedKeys[position] = key
        }
        return IndexSet(highlightedKeys.keys)
    }
}
