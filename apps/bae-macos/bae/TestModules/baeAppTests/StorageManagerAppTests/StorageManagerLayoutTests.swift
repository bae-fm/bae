import AppKit
import BaeKit
import Testing

@testable import Fixtures
@testable import MacServices
@testable import StorageCells
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Storage manager layout")
struct StorageManagerLayoutTests {
    @Test("queue messages resolve from the BaeKit catalog")
    func queueMessagesResolveFromBaeKitCatalog() {
        #expect(localizedCoreString("core.queue.uploading", 3) == "3 uploading")
    }

    @Test("selecting a release with no transfer keeps the table's height")
    func selectingReleaseWithoutTransferKeepsAvailableHeight() async throws {
        try await withManager(
            takesKey: false,
            size: NSSize(width: 700, height: 400)
        ) {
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
        try await withManager(
            takesKey: false,
            size: NSSize(width: 940, height: 600)
        ) {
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
        takesKey: Bool = true,
        size: NSSize,
        _ body: (HarnessWindow, StorageTable, NSScrollView) async throws -> Void
    ) async throws {
        try await StorageManagerFixture.open(
            takesKey: takesKey,
            inspectorPresented: false
        ) {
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
        try #require(HostedInput.focus(table, in: run.window))
        try HostedInput.click(row: row, in: table)
        try await run.settled()
        let coordinator = try #require(table.delegate as? MacTable.Coordinator)
        try #require(table.selectedRowIndexes == [row])
        let releaseId = StorageManagerFixture.rows[row].id
        try #require(
            coordinator.storageManagerStore.answered(for: [releaseId])?
                .held?
                .sole?
                .releaseId == releaseId
        )
    }

    private func withInspectorTable(
        _ body: (HarnessWindow, StorageTable, NSScrollView) async throws -> Void
    ) async throws {
        try await withManager(
            takesKey: false,
            size: NSSize(width: 940, height: 600)
        ) {
            run,
            table,
            scrollView in
            try #require(HostedInput.focus(table, in: run.window))
            try await body(run, table, scrollView)
        }
    }
}

extension StorageManagerLayoutTests {
    @Test("clearing the selection keeps the inspector open")
    func clearingSelectionKeepsInspectorOpen() async throws {
        try await withInspectorTable {
            run,
            tableView,
            tableScrollView in
            let widthClosed = tableScrollView.frame.width
            try HostedInput.doubleClick(row: 1, in: tableView)
            try await run.settled("the inspector to open") {
                tableScrollView.frame.width < widthClosed - 100
            }
            let widthWithSelection = tableScrollView.frame.width

            try HostedInput.click(row: 1, in: tableView, modifiers: .command)
            try await run.settled()
            try #require(tableView.selectedRowIndexes.isEmpty)

            #expect(abs(tableScrollView.frame.width - widthWithSelection) <= 1)
        }
    }

    @Test("double-clicking a release toggles the inspector")
    func doubleClickingReleaseTogglesInspector() async throws {
        try await withInspectorTable {
            run,
            tableView,
            tableScrollView in
            let widthBeforeOpening = tableScrollView.frame.width

            try HostedInput.doubleClick(row: 0, in: tableView)
            try await run.settled("the inspector to open") {
                tableScrollView.frame.width < widthBeforeOpening - 100
            }

            try HostedInput.doubleClick(row: 0, in: tableView)
            try await run.settled("the inspector to close") {
                abs(tableScrollView.frame.width - widthBeforeOpening) <= 1
            }
        }
    }

    @Test("a second double-click closes the inspector before core answers")
    func secondDoubleClickClosesInspectorBeforeCoreAnswers() async throws {
        try await withInspectorTable {
            run,
            tableView,
            tableScrollView in
            let widthBeforeOpening = tableScrollView.frame.width

            // Both double-clicks in one turn of the main actor, before core
            // can answer for the selection the first one made.
            try HostedInput.doubleClick(row: 0, in: tableView)
            try HostedInput.doubleClick(row: 0, in: tableView)
            let coordinator = try #require(
                tableView.delegate as? MacTable.Coordinator
            )
            try await run.settled("the selection to reach the store") {
                coordinator.storageManagerStore.answered(
                    for: [StorageManagerFixture.rows[0].id]
                )?
                .held != nil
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

            let menu = try #require(coordinator.rowMenu(forRow: 0))
            let titles = menu.entries
                .compactMap {
                    entry -> String? in
                    if case .item(let item) = entry { return item.title }
                    return nil
                }
            #expect(titles.contains(String(localized: "Inspect")))
        }
    }
}

extension StorageManagerLayoutTests {
    @Test("double-clicking the edge after a heading fits its column")
    func doubleClickingAnEdgeFitsItsColumn() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            run,
            table,
            _ in
            try await run.withKeyFocus {
                let column = try #require(
                    table.tableColumns.first { $0.title == "Artist" }
                )
                let before = column.width
                let release = try #require(
                    table.tableColumns.first { $0.title == "Release" }
                )
                let releaseBefore = release.width
                let over = try await run.overBudget(
                    .storageManager(.fitColumn),
                    settling: "the column to narrow",
                    until: { column.width < before }
                ) {
                    try doubleClickEdge(of: column, in: table, run: run)
                }
                let artists = try run.texts()
                    .filter { $0.text.hasPrefix("Artist 0") }
                #expect(artists.count == 4)
                #expect(artists.allSatisfy { $0.frame.width < column.width })
                #expect(release.width - releaseBefore == before - column.width)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// The standard layout stores the release column at its least width, which
    /// its titles here fit in, while the table shows it wider.
    @Test("fitting the release column keeps the width the others leave")
    func fittingTheReleaseColumnLeavesNoWidthEmpty() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            run,
            table,
            scrollView in
            let release = try #require(
                table.tableColumns.first { $0.title == "Release" }
            )
            let shown = release.width
            try #require(shown > release.minWidth)

            try await run.withKeyFocus {
                for _ in 1...2 {
                    let over = try await run.overBudget(
                        .storageManager(.fitReleaseColumn)
                    ) {
                        try doubleClickEdge(of: release, in: table, run: run)
                    }

                    #expect(release.width == shown)
                    #expect(
                        table.tableColumns.map(\.width).reduce(0, +)
                            == scrollView.contentSize.width
                    )
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                }
            }
        }
    }

    @Test("fitting the release column widens it for a long title")
    func fittingTheReleaseColumnShowsALongTitle() async throws {
        let long = PreviewData.storageRow(
            index: 1,
            title: String(repeating: "Long album title ", count: 6),
            artist: "Artist 01",
            transitioning: false,
            status: .onOneDevice,
            actions: [],
            fileCount: 1,
            totalSize: 1
        )
        try await StorageManagerFixture.open(
            rows: [long],
            inspectorPresented: false
        ) { run, table in
            // Narrower than the other columns and the release column's least
            // width together.
            run.window.setContentSize(NSSize(width: 940, height: 600))
            try await run.settled()
            let release = try #require(
                table.tableColumns.first { $0.title == "Release" }
            )
            try #require(release.width == release.minWidth)

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .storageManager(.widenReleaseColumn),
                    settling: "the release column to widen",
                    until: { release.width > release.minWidth }
                ) {
                    try doubleClickEdge(of: release, in: table, run: run)
                }

                let title = try #require(
                    try run.texts().first { $0.text == long.album.title }
                )
                #expect(title.frame.width < release.width)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("dragging a column's edge gives the release column the rest")
    func draggingAnEdgeGivesTheReleaseColumnTheRest() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            run,
            table,
            scrollView in
            let column = try #require(
                table.tableColumns.first { $0.title == "Artist" }
            )
            let before = column.width
            let release = try #require(
                table.tableColumns.first { $0.title == "Release" }
            )
            let releaseBefore = release.width

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .storageManager(.dragColumn),
                    settling: "the release column to widen",
                    until: { release.width > releaseBefore }
                ) {
                    try dragEdge(of: column, by: -30, in: table, run: run)
                }

                #expect(column.width == before - 30)
                #expect(release.width == releaseBefore + 30)
                #expect(
                    table.tableColumns.map(\.width).reduce(0, +)
                        == scrollView.contentSize.width
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("dragging the release column's edge narrower leaves no width empty")
    func draggingTheReleaseColumnNarrowerLeavesNoWidthEmpty() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            run,
            table,
            _ in
            let release = try #require(
                table.tableColumns.first { $0.title == "Release" }
            )
            let shown = release.width

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .storageManager(.narrowReleaseColumn)
                ) {
                    try dragEdge(of: release, by: -30, in: table, run: run)
                }

                // The width the drag gave the column before the person let
                // go.
                let coordinator = try #require(
                    table.delegate as? MacTable.Coordinator
                )
                let dragged = coordinator.layout.wrappedValue.columns
                    .first { $0.column == .release }
                #expect(dragged?.width == shown - 30)
                #expect(release.width == shown)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("dragging the release column's edge wider keeps that width")
    func draggingTheReleaseColumnWiderKeepsItsWidth() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            run,
            table,
            _ in
            let release = try #require(
                table.tableColumns.first { $0.title == "Release" }
            )
            let shown = release.width

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .storageManager(.widenDraggedReleaseColumn),
                    settling: "the release column to widen",
                    until: { release.width > shown }
                ) {
                    try dragEdge(of: release, by: 30, in: table, run: run)
                }

                #expect(release.width == shown + 30)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Drags the separator after `column`'s heading `distance` points to the
    /// right and lets go.
    private func dragEdge(
        of column: NSTableColumn,
        by distance: CGFloat,
        in table: StorageTable,
        run: HarnessWindow
    ) throws {
        let start = try edge(after: column, in: table)
        let end = NSPoint(x: start.x + distance, y: start.y)
        try HostedInput.track(
            in: run.window,
            at: start,
            draggedTo: end,
            releasedAt: end
        )
    }

    /// The point on the separator after `column`'s heading, in the window's
    /// coordinates.
    private func edge(
        after column: NSTableColumn,
        in table: StorageTable
    ) throws -> NSPoint {
        let header = try #require(table.headerView)
        let rect = header.headerRect(
            ofColumn: table.column(withIdentifier: column.identifier)
        )
        return header.convert(NSPoint(x: rect.maxX, y: rect.midY), to: nil)
    }

    /// Double-clicks the separator after `column`'s heading.
    private func doubleClickEdge(
        of column: NSTableColumn,
        in table: StorageTable,
        run: HarnessWindow
    ) throws {
        try HostedInput.trackedDoubleClick(
            at: try edge(after: column, in: table),
            in: run.window
        )
    }

    @Test("a choice in the headings' menu hides its column")
    func theHeadingsMenuHidesAColumn() async throws {
        try await withManager(size: NSSize(width: 1_440, height: 900)) {
            run,
            table,
            _ in
            try await run.withKeyFocus {
                let column = try #require(
                    table.tableColumns.first { $0.title == "Media" }
                )
                try run.rightClick(
                    headingOf: table.column(
                        withIdentifier: column.identifier
                    ),
                    in: table
                )
                let over = try await run.overBudget(
                    .storageManager(.hideColumn),
                    settling: "the column to hide",
                    until: { column.isHidden }
                ) {
                    try await run.chooseInMenu("Media")
                }
                #expect(try !run.lists("Media"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
