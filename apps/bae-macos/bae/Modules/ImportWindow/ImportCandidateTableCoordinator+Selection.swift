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
/// from the release picked last to the one core says, and typed letters to the
/// release core says they name, loaded or not.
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
            key: { [self] in clickedKey(at: $0) }
        )
        switch request.answer {
        case .unchanged:
            logger.debug(
                "The proposal of rows \(Array(proposed)) leaves the selection as it was: it names no change to the keys, as one that lands on a group header or a row still loading names none"
            )
            return tableView.selectedRowIndexes
        case .change(let edit, let pick):
            endPendingPlace()
            onPersonActed()
            listSlot.editSelection(edit, pick: pick)
            return rows(selecting: listSlot.selection.keys)
        }
    }

    /// AppKit asks here, for each letter typed, which row the letters typed
    /// so far, `searchString`, name. Core answers that from every row of the
    /// list, loaded or not, and the table shows the answer when it comes.
    /// AppKit reads no further letter after an answer of no row, so it gets a
    /// row, which the table does not take.
    func tableView(
        _: NSTableView,
        nextTypeSelectMatchFromRow startRow: Int,
        toRow _: Int,
        for searchString: String
    ) -> Int {
        tableView?.takeNoRowFromThisPress()
        let run = listSlot.selection.typingRun(of: searchString)
        pressKey(.typed(searchString, run: run))
        return startRow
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

    /// Select every row the list shows, loaded or not: core's keys, not the
    /// table's Select All, which knows only the rows it has loaded.
    func selectAllShown() {
        keyStep.drop()
        onPersonActed()
        listSlot.selection.selectAll()
    }

    /// Move the selection as `press`, an arrow key or typed letters, says,
    /// and show the row it picks.
    func pressKey(_ press: ImportListKeyPress) {
        keyStep.press(press) { [weak self] press in
            guard let self else { return false }
            switch press {
            case .arrow(let arrow):
                guard let top = topRow,
                    let release = await listSlot.selection.press(
                        arrow,
                        top: top
                    )
                else { return false }
                show(release)
                return true
            case .typed(let text, let run):
                if let release = await listSlot.selection.selectTyped(
                    text,
                    run: run
                ) {
                    show(release)
                }
                // Letters that name no release leave the selection, and the
                // press that waits still runs.
                return true
            }
        }
    }

    /// Show the release a key press picked.
    private func show(_ release: BridgeImportListRelease) {
        // The page holds this starts live as long as their rows show, so
        // they are no part of the press's command.
        UnansweredCommand.apart {
            loadCurrentRows()
            endPendingPlace()
            onPersonActed()
            showBelowPinnedHeader(Int(release.position))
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
