import AppKit
import BaeKit
import Testing

@testable import StorageCells
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport

@MainActor
@Suite("Storage manager layout")
struct StorageManagerLayoutTests {
    @Test("queue messages resolve from the BaeKit catalog")
    func queueMessagesResolveFromBaeKitCatalog() {
        #expect(localizedCoreString("core.queue.uploading", 3) == "3 uploading")
    }

    @Test("selecting a release with no transfer keeps the table's height")
    func selectingReleaseWithoutTransferKeepsAvailableHeight() async throws {
        try await withManager(size: NSSize(width: 700, height: 400)) {
            run,
            tableView,
            tableScrollView in
            let heightBeforeSelection = tableScrollView.frame.height

            try await select(3, in: tableView, run: run)

            let heightAfterSelection = tableScrollView.frame.height
            #expect(heightAfterSelection >= heightBeforeSelection - 1)
        }
    }

    @Test("selecting a release does not change the table's width")
    func selectingReleaseDoesNotPresentTransferInspector() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) {
            run,
            tableView,
            tableScrollView in
            let widthBeforeSelection = tableScrollView.frame.width

            try await select(0, in: tableView, run: run)

            #expect(
                abs(tableScrollView.frame.width - widthBeforeSelection) <= 1
            )
        }
    }

    @Test("the release list is a flat table")
    func releaseListUsesFlatTable() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) {
            _,
            _,
            scrollView in
            #expect(!(scrollView.documentView is NSOutlineView))
        }
    }

    /// The release column takes the width the others leave wherever the
    /// person moves it, and the others keep theirs.
    @Test("the release column takes the width the others leave")
    func tableUsesIntentionalColumnSizing() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            _,
            tableView,
            scrollView in
            #expect(
                tableView.columnAutoresizingStyle
                    == .uniformColumnAutoresizingStyle
            )
            #expect(
                tableView.tableColumns
                    .filter { $0.resizingMask.contains(.autoresizingMask) }
                    .map(\.identifier.rawValue) == [
                        StorageTableColumn.release.rawValue
                    ]
            )
            #expect(scrollView.hasHorizontalScroller)
        }
    }

    private func withManager(
        size: NSSize,
        _ body: (HarnessWindow, StorageTable, NSScrollView) async throws -> Void
    ) async throws {
        try await StorageManagerFixture.open(inspectorPresented: false) {
            run,
            table in
            run.window.setContentSize(size)
            try await run.settled()
            try await body(run, table, #require(table.enclosingScrollView))
        }
    }

    private func select(
        _ row: Int,
        in table: StorageTable,
        run: HarnessWindow
    ) async throws {
        try await click(row, in: table, run: run)
        let coordinator = try #require(table.delegate as? MacTable.Coordinator)
        try #require(table.selectedRowIndexes == [row])
        try #require(
            coordinator.storageManagerStore.soleRelease
                == StorageManagerFixture.rows[row].id
        )
    }

    private func click(
        _ row: Int,
        in table: StorageTable,
        run: HarnessWindow,
        modifiers: NSEvent.ModifierFlags = []
    ) async throws {
        try await run.withKeyFocus {
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: row, in: table, modifiers: modifiers)
            try await run.settled()
        }
    }

    private func doubleClick(_ table: StorageTable) throws {
        let action = try #require(table.doubleAction)
        try #require(NSApp.sendAction(action, to: table.target, from: table))
    }
}

extension StorageManagerLayoutTests {
    @Test("clearing the selection keeps the inspector open")
    func clearingSelectionKeepsInspectorOpen() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) {
            run,
            tableView,
            tableScrollView in
            let widthClosed = tableScrollView.frame.width
            tableView.selectRowIndexes(
                IndexSet(integer: 1),
                byExtendingSelection: false
            )
            try doubleClick(tableView)
            try await run.settled("the inspector to open") {
                tableScrollView.frame.width < widthClosed - 100
            }
            let widthWithSelection = tableScrollView.frame.width

            try await click(1, in: tableView, run: run, modifiers: .command)
            try #require(tableView.selectedRowIndexes.isEmpty)

            #expect(abs(tableScrollView.frame.width - widthWithSelection) <= 1)
        }
    }

    @Test("double-clicking a release toggles the inspector")
    func doubleClickingReleaseTogglesInspector() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) {
            run,
            tableView,
            tableScrollView in
            let widthBeforeOpening = tableScrollView.frame.width

            tableView.selectRowIndexes(
                IndexSet(integer: 0),
                byExtendingSelection: false
            )
            try doubleClick(tableView)
            try await run.settled("the inspector to open") {
                tableScrollView.frame.width < widthBeforeOpening - 100
            }

            try doubleClick(tableView)
            try await run.settled("the inspector to close") {
                abs(tableScrollView.frame.width - widthBeforeOpening) <= 1
            }
        }
    }

    @Test("a second double-click closes the inspector before core answers")
    func secondDoubleClickClosesInspectorBeforeCoreAnswers() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) {
            run,
            tableView,
            tableScrollView in
            let widthBeforeOpening = tableScrollView.frame.width

            tableView.selectRowIndexes(
                IndexSet(integer: 0),
                byExtendingSelection: false
            )
            // Both double-clicks in one turn of the main actor, before core
            // can answer for the selection the first one made.
            try doubleClick(tableView)
            try doubleClick(tableView)
            let coordinator = try #require(
                tableView.delegate as? MacTable.Coordinator
            )
            try await run.settled("the selection to reach the store") {
                coordinator.storageManagerStore.soleRelease != nil
            }

            #expect(abs(tableScrollView.frame.width - widthBeforeOpening) <= 1)
        }
    }

    @Test("a release's context menu offers Inspect")
    func releaseContextMenuOffersInspect() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) {
            _,
            tableView,
            _ in
            let coordinator = try #require(
                tableView.delegate as? MacTable.Coordinator
            )

            let titles = coordinator.contextEntries(forRow: 0)
                .compactMap {
                    entry -> String? in
                    if case .item(let item) = entry { return item.title }
                    return nil
                }
            #expect(titles.contains(String(localized: "Inspect")))
        }
    }
}
