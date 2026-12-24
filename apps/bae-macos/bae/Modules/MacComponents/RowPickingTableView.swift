import AppKit
import MacServices

/// A table whose rows a person picks, and whose selection the screen keeps
/// apart from it. The table keeps the mouse or key press it is handling, so
/// the screen can read the modifier keys and the pressed row behind each
/// selection change the table proposes. Select All asks the screen to select
/// every row the list shows, not only the rows the table has loaded.
open class RowPickingTableView: HeaderFirstTableView {
    /// The mouse or key press the table is handling, while it handles it.
    public private(set) var handlingEvent: NSEvent?
    /// Select every row the list shows, loaded or not.
    public var onSelectAll: (() -> Void)?
    /// A mouse button pressed on the table, before the table takes it.
    public var onPointerPress: (() -> Void)?
    /// Answer an Up or Down arrow press in place of the table moving its own
    /// selection.
    public var onArrow: ((ArrowPress) -> Void)?

    open override func mouseDown(with event: NSEvent) {
        onPointerPress?()
        handling(event) { super.mouseDown(with: event) }
    }

    open override func rightMouseDown(with event: NSEvent) {
        onPointerPress?()
        super.rightMouseDown(with: event)
    }

    open override func keyDown(with event: NSEvent) {
        if let onArrow, let press = Self.arrowPress(event) {
            onArrow(press)
            return
        }
        handling(event) { super.keyDown(with: event) }
    }

    open override func selectAll(_ sender: Any?) {
        onSelectAll?()
    }

    /// The row `event` pressed, for a click on a row.
    public func pressedRow(_ event: NSEvent) -> Int? {
        guard event.type == .leftMouseDown else { return nil }
        let row = row(at: convert(event.locationInWindow, from: nil))
        return row >= 0 ? row : nil
    }

    /// The arrow press `event` is: Up or Down, with no key held but Shift.
    private static func arrowPress(_ event: NSEvent) -> ArrowPress? {
        let held = event.modifierFlags
        guard held.isDisjoint(with: [.command, .control, .option]) else {
            return nil
        }
        switch event.specialKey {
        case .upArrow?:
            return ArrowPress(down: false, extend: held.contains(.shift))
        case .downArrow?:
            return ArrowPress(down: true, extend: held.contains(.shift))
        default:
            return nil
        }
    }

    private func handling(_ event: NSEvent, _ handle: () -> Void) {
        let outer = handlingEvent
        handlingEvent = event
        defer { handlingEvent = outer }
        handle()
    }
}
