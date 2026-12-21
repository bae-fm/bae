import Observation

/// Up next and Playing from share one pointer. A cell keeps its hover
/// while the table replaces the entry under the pointer.
@MainActor
final class QueueRowHover {
    @MainActor
    @Observable
    final class Cell {
        fileprivate(set) var isHovered = false
    }

    private weak var current: Cell?
    private var initialEntry: String?

    init(entryId: String? = nil) {
        initialEntry = entryId
    }

    func track(_ cell: Cell, entryId: String, pointerInside: Bool) {
        if pointerInside || entryId == initialEntry {
            enter(cell)
        }
        else {
            exit(cell)
        }
    }

    func enter(_ cell: Cell) {
        guard current !== cell else { return }
        clear()
        current = cell
        cell.isHovered = true
    }

    func exit(_ cell: Cell) {
        // One cell's exit can arrive after another cell's enter.
        if current === cell { clear() }
    }

    func clear() {
        initialEntry = nil
        current?.isHovered = false
        current = nil
    }
}
