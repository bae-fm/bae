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
/// reads each proposal as the change it makes to the kept keys. A Shift-click
/// and Select All take their keys from core, which reads every row between
/// two rows, or every row the list shows, loaded or not. The arrow keys move
/// from the release picked last to the one core says, loaded or not.
extension ImportCandidateTableCoordinator {
    func tableView(
        _ tableView: NSTableView,
        selectionIndexesForProposedSelection proposed: IndexSet
    ) -> IndexSet {
        let table = tableView as? ImportCandidateTableView
        // With no press being handled, no keys are held.
        let event = table?.handlingEvent
        let request = ImportListSelectionRequest(
            proposed: proposed,
            current: tableView.selectedRowIndexes,
            gesture: SelectionGesture(event?.modifierFlags ?? []),
            target: event.flatMap { table?.pressedRow($0) },
            picked: listSlot.selection.picked,
            key: { [self] in seenItem(at: $0)?.selectionKey }
        )
        switch request.answer {
        case .unchanged:
            logger.debug(
                "The proposal of rows \(Array(proposed)) leaves the selection as it was: it names no change to the keys, as one that lands on a group header or a row still loading names none"
            )
            return tableView.selectedRowIndexes
        case .change(let edit, let pick):
            endPendingPlace()
            onPersonSelected()
            listSlot.editSelection(edit, pick: pick)
            return rows(selecting: listSlot.selection.keys)
        }
    }

    /// Select every row the list shows, loaded or not: core's keys, not the
    /// table's Select All, which knows only the rows it has loaded.
    func selectAllShown() {
        keyStep.drop()
        onPersonSelected()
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
                onPersonSelected()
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

    /// The positions of the loaded rows whose candidates `keys` names.
    private func rows(selecting keys: Set<Data>) -> IndexSet {
        var rows = IndexSet()
        guard !keys.isEmpty else { return rows }
        for (position, _) in list.loadedEntries where position < rowCount {
            guard let key = list.row(at: position)?.selectionKey,
                keys.contains(key)
            else { continue }
            rows.insert(position)
        }
        return rows
    }
}
