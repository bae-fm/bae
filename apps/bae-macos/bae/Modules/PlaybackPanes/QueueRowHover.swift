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
        current?.isHovered = false
        current = nil
    }
}
