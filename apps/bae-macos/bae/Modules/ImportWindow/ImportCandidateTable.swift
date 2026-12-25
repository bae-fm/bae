import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Combine
import MacServices
import SwiftUI

/// The import list's rows as an AppKit table: one row per position of core's
/// flat list, headers included, every row one height, unloaded positions
/// drawn blank until their page lands. Each row is the SwiftUI view the list
/// has always drawn, hosted in a cell.
///
/// The screen keeps the selection as the keys of the rows the person
/// selected, and each update sets the table's highlight from them. What a
/// person does to the rows (clicks, Command- and Shift-clicks, arrow keys,
/// typing a row's first letters, Select All) changes the kept keys. A
/// Shift-click, Select All and the arrow keys take their keys from core.
struct ImportCandidateTable: NSViewRepresentable {
    let list: PaginatedList<BridgeImportListItem>
    let importStore: ImportStore
    /// Holds the person's place in the list across tab switches.
    let listSlot: ImportListSlot
    let actions: ImportListEntryActions
    /// Positions a reveal asks to see, scrolled to the middle of the table.
    let reveals: AnyPublisher<Int, Never>
    /// Whether a reveal is on its way, which does the scrolling until it
    /// lands. The table alone reads it, so a reveal that starts or ends
    /// redraws nothing else.
    @Binding
    var revealInProgress: Bool
    /// The person changed the selection or scrolled the list.
    let onPersonActed: () -> Void

    @Environment(ImageStore.self)
    private var imageStore
    @Environment(Importer.self)
    private var importer: Importer?
    @Environment(\.importPercents)
    private var importPercents
    @Environment(OutboxStore.self)
    private var outboxStore
    @Environment(\.surfaceTone)
    private var tone
    @Environment(\.accentChoice)
    private var accent
    @Environment(\.commandCount)
    private var commandCount

    private var rowEnvironment: ImportListRowEnvironment {
        ImportListRowEnvironment(
            imageStore: imageStore,
            importer: importer,
            importPercents: importPercents,
            outboxStore: outboxStore,
            appearance: HostedAppearance(
                tone: tone,
                accent: accent
            )
        )
    }

    func makeCoordinator() -> ImportCandidateTableCoordinator {
        ImportCandidateTableCoordinator(
            list: list,
            importStore: importStore,
            listSlot: listSlot,
            actions: actions,
            environment: rowEnvironment,
            onPersonActed: onPersonActed,
            counting: commandCount
        )
    }

    func makeNSView(context: Context) -> NSScrollView {
        let tableView = ImportCandidateTableView()
        tableView.style = .plain
        tableView.headerView = nil
        tableView.backgroundColor = .clear
        tableView.intercellSpacing = .zero
        tableView.rowHeight = ImportCandidateTableLayout.rowHeight
        tableView.usesAutomaticRowHeights = false
        // The coordinator pins the header of the group on top itself; a
        // floating group row would answer `row(at:)` for the row under it.
        tableView.floatsGroupRows = false
        tableView.allowsMultipleSelection = true
        tableView.allowsEmptySelection = true
        tableView.allowsTypeSelect = true
        tableView.focusRingType = .none
        tableView.setAccessibilityIdentifier("import-list")
        tableView.columnAutoresizingStyle = .uniformColumnAutoresizingStyle
        let column = NSTableColumn(
            identifier: NSUserInterfaceItemIdentifier("entry")
        )
        column.resizingMask = .autoresizingMask
        column.isEditable = false
        tableView.addTableColumn(column)

        let scrollView = NSScrollView()
        scrollView.documentView = tableView
        scrollView.hasVerticalScroller = true
        scrollView.autohidesScrollers = true
        scrollView.drawsBackground = false
        scrollView.automaticallyAdjustsContentInsets = false
        context.coordinator.attach(
            tableView,
            in: scrollView,
            reveals: reveals
        )
        return scrollView
    }

    func updateNSView(_: NSScrollView, context: Context) {
        let coordinator = context.coordinator
        coordinator.actions = actions
        coordinator.environment = rowEnvironment
        coordinator.onPersonActed = onPersonActed
        // Reading these `@Observable` fields here is what makes SwiftUI
        // update the table when the list delivers or the kept keys change.
        let rows = ImportCandidateTableRows(
            count: list.positionCount,
            revision: list.contentRevision
        )
        coordinator.update(
            list: list,
            rows: rows,
            shownSelected: listSlot.selection.keys,
            revealing: revealInProgress
        )
    }

    static func dismantleNSView(
        _: NSScrollView,
        coordinator: ImportCandidateTableCoordinator
    ) {
        coordinator.detach()
    }
}

// periphery:ignore - compared to tell a changed list, never read.
/// Which rows a table shows of its list: how many, and the revision of
/// their content.
struct ImportCandidateTableRows: Equatable {
    let count: Int
    let revision: UInt64
}
