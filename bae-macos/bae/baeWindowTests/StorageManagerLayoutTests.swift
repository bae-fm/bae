import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

@MainActor
@Suite("Storage manager layout")
struct StorageManagerLayoutTests {
    @Test("queue messages resolve from the BaeKit catalog")
    func queueMessagesResolveFromBaeKitCatalog() {
        #expect(localizedCoreString("core.queue.uploading", 3) == "3 uploading")
    }

    @Test("selecting a release with no transfer keeps the table's height")
    func selectingReleaseWithoutTransferKeepsAvailableHeight() async throws {
        let size = NSSize(width: 700, height: 400)
        let scene = StorageManagerPreviewScene(
            downloads: [],
            outputs: [],
            uploads: []
        )
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let heightBeforeSelection = tableScrollView.frame.height

            tableView.selectRowIndexes(
                IndexSet(integer: 3),
                byExtendingSelection: false
            )
            try await SnapshotTestSupport.settle(host, answering: scene.answers)

            let heightAfterSelection = tableScrollView.frame.height
            #expect(heightAfterSelection >= heightBeforeSelection - 1)
        }
    }

    @Test("selecting a release does not change the table's width")
    func selectingReleaseDoesNotPresentTransferInspector() async throws {
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene()
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let widthBeforeSelection = tableScrollView.frame.width

            tableView.selectRowIndexes(
                IndexSet(integer: 0),
                byExtendingSelection: false
            )
            try await SnapshotTestSupport.settle(host, answering: scene.answers)

            #expect(
                abs(tableScrollView.frame.width - widthBeforeSelection) <= 1
            )
        }
    }

    @Test("the release list is a flat table")
    func releaseListUsesFlatTable() async throws {
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene()
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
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
        let size = NSSize(width: 1_440, height: 900)
        let scene = StorageManagerPreviewScene()
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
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

    /// Settle the manager once its list holds its first page. Its read is
    /// asked from the view's task, so until the list is there an idle tree
    /// with no read unanswered may be one that has not asked yet.
    private func settleFirstPage(
        of scene: StorageManagerPreviewScene,
        in host: NSView
    ) async throws {
        try await Wait.until { scene.store.list != nil }
        try await SnapshotTestSupport.settle(host, answering: scene.answers)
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
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene(
            selectedReleaseId: "rel-row-1",
            inspectorPresented: true
        )
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
            let tableScrollView = try #require(storageTable(in: host))
            let tableView = try #require(
                tableScrollView.documentView as? NSTableView
            )
            let widthWithSelection = tableScrollView.frame.width

            tableView.deselectAll(nil)
            try await SnapshotTestSupport.settle(host, answering: scene.answers)

            #expect(abs(tableScrollView.frame.width - widthWithSelection) <= 1)
        }
    }

    @Test("double-clicking a release toggles the inspector")
    func doubleClickingReleaseTogglesInspector() async throws {
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene()
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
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
            try await SnapshotTestSupport.settle(host, answering: scene.answers)

            #expect(tableScrollView.frame.width < widthBeforeOpening - 100)

            #expect(
                NSApp.sendAction(action, to: tableView.target, from: tableView)
            )
            try await SnapshotTestSupport.settle(host, answering: scene.answers)
            #expect(abs(tableScrollView.frame.width - widthBeforeOpening) <= 1)
        }
    }

    @Test("a release's context menu offers Inspect")
    func releaseContextMenuOffersInspect() async throws {
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene()
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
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
