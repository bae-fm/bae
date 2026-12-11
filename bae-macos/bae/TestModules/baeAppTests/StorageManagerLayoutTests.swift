import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import StorageCells
@testable import StorageManager
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Suite("Storage manager layout")
struct StorageManagerLayoutTests {
    @Test("queue messages resolve from the BaeKit catalog")
    func queueMessagesResolveFromBaeKitCatalog() {
        #expect(localizedCoreString("core.queue.uploading", 3) == "3 uploading")
    }

    @Test("selecting a release with no transfer keeps the table's height")
    func selectingReleaseWithoutTransferKeepsAvailableHeight() async throws {
        try await withManager(size: NSSize(width: 700, height: 400)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let heightBeforeSelection = tableScrollView.frame.height

            try await select(3, in: tableView, host: host)

            let heightAfterSelection = tableScrollView.frame.height
            #expect(heightAfterSelection >= heightBeforeSelection - 1)
        }
    }

    @Test("selecting a release does not change the table's width")
    func selectingReleaseDoesNotPresentTransferInspector() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let widthBeforeSelection = tableScrollView.frame.width

            try await select(0, in: tableView, host: host)

            #expect(
                abs(tableScrollView.frame.width - widthBeforeSelection) <= 1
            )
        }
    }

    @Test("the release list is a flat table")
    func releaseListUsesFlatTable() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )

            #expect(!(tableView is NSOutlineView))
        }
    }

    /// The release column takes the width the others leave wherever the
    /// person moves it, and the others keep theirs.
    @Test("the release column takes the width the others leave")
    func tableUsesIntentionalColumnSizing() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) { host in
            let scrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                scrollView.documentView as? NSTableView
            )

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

    /// The Storage Manager over the app's own stores and core, in a window of
    /// `size`, with the fixture library's releases in its table. The library
    /// has no transfers.
    private func withManager(
        size: NSSize,
        _ body: (NSView) async throws -> Void
    ) async throws {
        try await HostedInApp.hosting(
            MacStorageWindow().frame(width: size.width, height: size.height),
            size: size
        ) { _, host in
            try await settleFirstPage(in: host)
            try await body(host)
        }
    }

    /// Settle the manager once its table shows the releases. The list is
    /// read from the view's task, so an idle tree may be one that has not
    /// asked yet: the wait is for the table's rows.
    private func settleFirstPage(in host: NSView) async throws {
        try await Wait.untilLaidOut(host) {
            (storageTable(in: host)?.documentView as? NSTableView)
                .map { $0.numberOfRows > 3 } ?? false
        }
        try await SnapshotTestSupport.settle(host)
    }

    /// Click row `row`, and return once core has answered for the
    /// selection and the window has come to rest.
    private func select(
        _ row: Int,
        in tableView: NSTableView,
        host: NSView
    ) async throws {
        let coordinator = try #require(
            tableView.delegate as? MacTable.Coordinator
        )
        // A click, as the person selects: the table tells the window of a
        // selection it proposes, not of one set in code.
        try ImportListHosting.press(row: row, in: tableView)
        try await Wait.untilLaidOut(host) {
            coordinator.storageManagerStore.soleRelease != nil
        }
        try await SnapshotTestSupport.settle(host)
    }

    private func storageTable(in host: NSView) -> NSScrollView? {
        SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? NSScrollView }
            .first { $0.documentView is NSTableView }
    }
}

extension StorageManagerLayoutTests {
    @Test("clearing the selection keeps the inspector open")
    func clearingSelectionKeepsInspectorOpen() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let action = try #require(tableView.doubleAction)
            let widthClosed = tableScrollView.frame.width
            tableView.selectRowIndexes(
                IndexSet(integer: 1),
                byExtendingSelection: false
            )
            #expect(
                NSApp.sendAction(action, to: tableView.target, from: tableView)
            )
            try await Wait.untilLaidOut(host) {
                tableScrollView.frame.width < widthClosed - 100
            }
            let widthWithSelection = tableScrollView.frame.width

            tableView.deselectAll(nil)
            try await SnapshotTestSupport.settle(host)

            #expect(abs(tableScrollView.frame.width - widthWithSelection) <= 1)
        }
    }

    @Test("double-clicking a release toggles the inspector")
    func doubleClickingReleaseTogglesInspector() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let action = try #require(tableView.doubleAction)
            let widthBeforeOpening = tableScrollView.frame.width

            tableView.selectRowIndexes(
                IndexSet(integer: 0),
                byExtendingSelection: false
            )
            #expect(
                NSApp.sendAction(action, to: tableView.target, from: tableView)
            )
            // The inspector opens once the core has read the selection.
            try await Wait.untilLaidOut(host) {
                tableScrollView.frame.width < widthBeforeOpening - 100
            }

            #expect(
                NSApp.sendAction(action, to: tableView.target, from: tableView)
            )
            try await Wait.untilLaidOut(host) {
                abs(tableScrollView.frame.width - widthBeforeOpening) <= 1
            }
        }
    }

    @Test("a second double-click closes the inspector before core answers")
    func secondDoubleClickClosesInspectorBeforeCoreAnswers() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let action = try #require(tableView.doubleAction)
            let widthBeforeOpening = tableScrollView.frame.width

            tableView.selectRowIndexes(
                IndexSet(integer: 0),
                byExtendingSelection: false
            )
            // Both double-clicks in one turn of the main actor, before core
            // can answer for the selection the first one made.
            #expect(
                NSApp.sendAction(action, to: tableView.target, from: tableView)
            )
            #expect(
                NSApp.sendAction(action, to: tableView.target, from: tableView)
            )
            let coordinator = try #require(
                tableView.delegate as? MacTable.Coordinator
            )
            try await Wait.untilLaidOut(host) {
                coordinator.storageManagerStore.soleRelease != nil
            }
            try await SnapshotTestSupport.settle(host)

            #expect(abs(tableScrollView.frame.width - widthBeforeOpening) <= 1)
        }
    }

    @Test("a release's context menu offers Inspect")
    func releaseContextMenuOffersInspect() async throws {
        try await withManager(size: NSSize(width: 940, height: 600)) { host in
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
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
