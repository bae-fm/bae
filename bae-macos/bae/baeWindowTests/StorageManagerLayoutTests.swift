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

    @Test("compact activity leaves the release table usable")
    func compactActivityLeavesReleaseTableUsable() async throws {
        let size = NSSize(width: 700, height: 400)
        let scene = StorageManagerPreviewScene(selectedReleaseId: "rel-row-1")
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
            let tableScrollView = try #require(storageTable(in: host))

            #expect(tableScrollView.frame.height >= 220)
        }
    }

    /// The rates stay the outbox's to report; the table draws an upload in
    /// its row's chip, with no bar or rate beside it.
    @Test("the table draws uploads in their chips, with no bars")
    func storageTableDrawsUploadsInTheirChipsWithoutBars() async throws {
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene()
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
            let row = try #require(
                PreviewData.storageRows(
                    PreviewData.storageRows,
                    uploading: PreviewData.defaultUploads
                )
                .first {
                    $0.release.id == PreviewData.uploadingRelease.releaseId
                }
            )
            // The scene's outbox moves this row's release and the total.
            #expect(
                PreviewData.uploadTransfers[row.release.id]?.throughputBps
                    == 3_200_000
            )
            #expect(PreviewData.uploadTotal.throughputBps == 6_800_000)
            let descendants = SnapshotTestSupport.descendants(of: host)
            #expect(!(descendants.contains { $0 is ProgressTrackNSView }))
        }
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

    @Test("the inspector's files start at the top, with no tabs or title bar")
    func inspectorFilesStartAtTopWithoutTabsOrTitleBar() async throws {
        let size = NSSize(width: 1_440, height: 900)
        let scene = StorageManagerPreviewScene(
            selectedReleaseId: "rel-row-4",
            inspectorPresented: true,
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
            let descendants = SnapshotTestSupport.descendants(of: host)
            #expect(
                !(descendants.compactMap { $0 as? NSSegmentedControl }
                    .contains { $0.segmentCount == 2 })
            )
            let fileList = try #require(inspectorFileList(in: host))
            let frame = fileList.convert(fileList.bounds, to: host)
            #expect(frame.minX > 400)
            #expect(abs(frame.minY - host.bounds.minY) <= 2)
            #expect(abs(frame.height - host.bounds.height) <= 2)
        }
    }

    @Test("the inspector's split fills the window's height")
    func inspectorSplitOccupiesFullWindowHeight() async throws {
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
            let splitView = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSSplitView }
                    .first
            )
            let splitFrame = splitView.convert(splitView.bounds, to: host)

            #expect(abs(splitFrame.height - host.bounds.height) <= 1)
        }
    }

    /// The inspector lists the release's files one line each, its upload's
    /// progress drawn once above them and none on any row.
    @Test("the inspector shows each file on one line")
    func inspectorShowsEachFileOnOneLine() async throws {
        let size = NSSize(width: 940, height: 700)
        let scene = StorageManagerPreviewScene(
            selectedReleaseId: "rel-row-1",
            inspectorPresented: true,
            downloads: [],
            outputs: []
        )
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            window.appearance = NSAppearance(named: .darkAqua)
            try await settleFirstPage(of: scene, in: host)

            let descendants = SnapshotTestSupport.descendants(of: host)
            let fileList = try #require(inspectorFileList(in: host))
            // The release's audio file and its cover, one line each: the
            // rows are SwiftUI views no AppKit tree counts, so the list's
            // content stands for them, over one line's height and under two
            // lines' for each.
            let content = try #require(fileList.documentView).frame.height
            #expect(content > 40, "\(content)")
            #expect(content < 80, "\(content)")
            #expect(
                !(descendants.compactMap { $0 as? NSSegmentedControl }
                    .contains { $0.segmentCount == 2 })
            )
            #expect(
                SnapshotTestSupport.descendants(of: fileList)
                    .compactMap { $0 as? ProgressTrackNSView }.count == 0
            )
            #expect(
                descendants.compactMap { $0 as? ProgressTrackNSView }.count
                    == 1,
                "the release's upload summary draws the one bar"
            )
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
    /// The inspector's file list: a SwiftUI scroll view to the right of the
    /// release table, which is the one scroll view of the tree holding a table.
    private func inspectorFileList(in host: NSView) -> NSScrollView? {
        SnapshotTestSupport.descendants(of: host)
            .compactMap { $0 as? NSScrollView }
            .last {
                !($0.documentView is NSTableView)
                    && $0.convert($0.bounds, to: host).minX > 400
            }
    }

    @Test("the inspector opens with no release selected")
    func inspectorOpensWithoutSelection() async throws {
        let size = NSSize(width: 940, height: 600)
        let scene = StorageManagerPreviewScene(inspectorPresented: true)
        try await SnapshotTestSupport.withHostedWindow(
            scene
                .frame(width: size.width, height: size.height),
            size: size
        ) { _, host in

            try await settleFirstPage(of: scene, in: host)
            let tableScrollView = try #require(storageTable(in: host))

            #expect(tableScrollView.frame.width < size.width - 100)
        }
    }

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
