import AppKit
import BaeKit
import BaeKitViews
import OSLog
import StorageCells
import SwiftUI

private let logger = Logger.bae("StorageTableColumns")

// MARK: - Column layout

/// The table's columns as the person arranges them: shown or hidden from the
/// header's menu, resized and reordered by dragging, and sized to their
/// content by double-clicking a header's divider. Each change is written to
/// the coordinator's `layout`, which the table applies.
extension MacTable.Coordinator {
    /// Show `layout` in the table: all of it the first time, and after that
    /// what changed since `appliedLayout`. The release column's width follows
    /// the window, which a width written before it moved would undo.
    func applyLayout(_ layout: StorageTableLayout) {
        guard layout != appliedLayout else { return }
        let previous = appliedLayout
        appliedLayout = layout
        // Moving and resizing columns here posts the notifications a person's
        // change does; none of them is a change to write back.
        applyingLayout = true
        defer { applyingLayout = false }
        // The table keeps its own width by resizing its release column, so a
        // column hidden or narrowed here would widen the release column by
        // as much: each column takes the layout's width with that off.
        let autoresizing = table.columnAutoresizingStyle
        table.columnAutoresizingStyle = .noColumnAutoresizing
        defer {
            table.columnAutoresizingStyle = autoresizing
            giveReleaseColumnTheRest()
        }
        for (index, entry) in layout.columns.enumerated() {
            let at = table.column(
                withIdentifier: NSUserInterfaceItemIdentifier(
                    entry.column.rawValue
                )
            )
            guard at >= 0 else {
                logger.error(
                    "The storage table has no \(entry.column.rawValue) column"
                )
                continue
            }
            let tableColumn = table.tableColumns[at]
            let before = previous?.columns
                .first {
                    $0.column == entry.column
                }
            if before?.hidden != entry.hidden {
                tableColumn.isHidden = entry.hidden
            }
            if before?.width != entry.width {
                tableColumn.width = entry.width
            }
            if at != index {
                table.moveColumn(at, toColumn: index)
            }
        }
    }

    /// Give the release column the width the others leave, as the table's
    /// autoresizing does when its width changes.
    private func giveReleaseColumnTheRest() {
        table.sizeToFit()
        // The table takes the width of its columns as they are now.
        table.tile()
    }

    /// The width that the shown columns other than `column` leave in view.
    private func width(leftBeside column: NSTableColumn) -> CGFloat {
        table.visibleRect.width
            - table.tableColumns
            .filter { $0 !== column && !$0.isHidden }
            .reduce(0) { $0 + $1.width }
    }

    /// Once the person lets go of a column's edge, give the release column
    /// the width the others leave. It keeps its width during a drag, so that
    /// the edge follows the pointer, and `sizeToFit` leaves it as it is while
    /// the header handles the press, as in the update that follows a fit. A
    /// drag or a fit of the release column's own edge past that width keeps
    /// the width it gave.
    func finishEdgeResize() {
        guard let column = edgeColumn else { return }
        edgeColumn = nil
        if column.identifier.rawValue == StorageTableColumn.release.rawValue,
            column.width >= width(leftBeside: column)
        {
            return
        }
        giveReleaseColumnTheRest()
    }

    /// Write the table's columns as they stand to `layout`, `fitted` at the
    /// width it is about to take.
    private func writeLayout(
        fitted: (column: StorageTableColumn, width: CGFloat)? = nil
    ) {
        guard !applyingLayout else { return }
        let columns = table.tableColumns.compactMap {
            tableColumn -> StorageTableLayout.Column? in
            guard
                let column = StorageTableColumn(
                    rawValue: tableColumn.identifier.rawValue
                )
            else {
                logger.error(
                    "No storage column for \(tableColumn.identifier.rawValue)"
                )
                return nil
            }
            return StorageTableLayout.Column(
                column: column,
                width: fitted.flatMap { $0.column == column ? $0.width : nil }
                    ?? tableColumn.width,
                hidden: tableColumn.isHidden
            )
        }
        guard let next = StorageTableLayout(holding: columns) else {
            logger.error("The storage table doesn't hold every column once")
            return
        }
        appliedLayout = next
        if layout.wrappedValue != next {
            layout.wrappedValue = next
        }
    }

    func tableViewColumnDidMove(_ notification: Notification) {
        writeLayout()
    }

    func tableViewColumnDidResize(_ notification: Notification) {
        // Only a width the person drags is kept: the release column also
        // follows the window's width, which is no choice of theirs.
        guard let headerView = table.headerView,
            headerView.resizedColumn >= 0
        else {
            return
        }
        edgeColumn = table.tableColumns[headerView.resizedColumn]
        writeLayout()
    }

    /// Double-clicking the divider after a column's header sizes the column
    /// to its header and the rows in view, the rows the list has loaded.
    func tableView(
        _ tableView: NSTableView,
        sizeToFitWidthOfColumn index: Int
    ) -> CGFloat {
        let tableColumn = tableView.tableColumns[index]
        guard
            let column = StorageTableColumn(
                rawValue: tableColumn.identifier.rawValue
            )
        else {
            logger.error(
                "No storage column for \(tableColumn.identifier.rawValue)"
            )
            return tableColumn.width
        }
        var width = max(
            column.minWidth,
            fittingWidth(of: column, at: index, in: tableView)
        )
        // The release column takes the width the others leave, so its fit
        // makes it no narrower than that.
        if column == .release {
            width = max(width, self.width(leftBeside: tableColumn))
        }
        edgeColumn = tableColumn
        writeLayout(fitted: (column, width))
        return width
    }

    /// The width `column`, at `index`, needs to show its header, sort
    /// indicator included, and each row in view whole.
    private func fittingWidth(
        of column: StorageTableColumn,
        at index: Int,
        in tableView: NSTableView
    ) -> CGFloat {
        var width: CGFloat = 0
        if let headerView = tableView.headerView {
            let bounds = headerView.headerRect(ofColumn: index)
            let header = tableView.tableColumns[index].headerCell
            width =
                header.cellSize(forBounds: bounds).width
                + header.sortIndicatorRect(forBounds: bounds).width
        }
        let rows = tableView.rows(in: tableView.visibleRect)
        for row in rows.location..<(rows.location + rows.length) {
            let cell = NSHostingView(
                rootView: content(forRow: row, column: column)
            )
            width = max(
                width,
                cell.fittingSize.width + tableView.intercellSpacing.width
            )
        }
        return ceil(width)
    }

    // MARK: Header menu

    /// Opens bae's columns menu where the right click `event` happened.
    func showColumnsMenu(in header: NSTableHeaderView, at event: NSEvent) {
        guard let window = header.window else { return }
        MacMenus.present(
            columnEntries(),
            over: window,
            at: .atClick(event),
            appearance: appearance,
            layoutDirection: layoutDirection
        )
    }

    /// One line per column, checked while it shows. The release column's
    /// line stays checked and can't be chosen: it always shows.
    func columnEntries() -> [MacMenuEntry] {
        let layout = layout.wrappedValue
        return StorageTableColumn.allCases.map { column in
            let shown = !layout.isHidden(column)
            return .item(
                MacMenuItem(
                    verbatim: column.title,
                    checked: shown,
                    disabled: !column.hideable
                ) { [self] in
                    setColumn(column, hidden: shown)
                }
            )
        }
    }

    /// Hide `column` if it shows, show it if it is hidden.
    private func setColumn(_ column: StorageTableColumn, hidden: Bool) {
        layout.wrappedValue = layout.wrappedValue.setting(
            column,
            hidden: hidden
        )
    }
}
