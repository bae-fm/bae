import AppKit
import BaeKit
import FakeCore
import Foundation
import ScratchDefaults
import SwiftUI
import Testing

@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport

/// The person's place in the import list's table: the row on top stays on
/// top as deliveries move it, the list narrowed anew opens at its first
/// selected row or its top, coming back to the tab finds the place again,
/// and the rows in view hold their pages.
@Suite("Import list place")
struct ImportCandidateTablePlaceTests {
    // MARK: The table

    // The tests below that change the list's rows while the table shows it
    // read a seeded list: the fixture library's candidates are written once,
    // as it opens, and no core write adds a folder, or a group, without files
    // on disk to scan.

    @MainActor
    @Test("the row on top stays on top when rows land above it")
    func deliveryKeepsTheRowOnTop() async throws {
        let source = MutableImportList(
            items: (0..<80).map(Self.candidateItem)
        )
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await Self.loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: Self.size
        ) { table in
            Self.scroll(table, toRow: 30)
            try await Wait.until { slot.place?.drawn.row == 30 }

            // Five folders land above the one on top.
            await source.replaceItems(
                (100..<105).map(Self.candidateItem)
                    + (0..<80).map(Self.candidateItem)
            )
            try await Wait.until(notices: [.scroll(of: table)]) {
                Self.topRow(of: table) == 35
            }
            // The table keeps the folder on top as the count or the rows
            // arrive, whichever comes first: wait for the rows too.
            try await Wait.until { slot.list?.idAt(35) == Self.stableKey(30) }
            #expect(Self.topRow(of: table) == 35)
        }
    }

    @MainActor
    @Test("coming back to the tab finds the row that was on top")
    func remountFindsThePlace() async throws {
        try await ImportListHosting.withApp { app in
            let slot = app.slot
            var key: String?
            try await app.hosting(size: Self.size) { table in
                Self.scroll(table, toRow: 30)
                try await app.settled(in: try #require(table.window))
                try await Wait.until {
                    slot.place?.drawn.row == 30 && slot.list?.idAt(30) != nil
                }
                key = slot.list?.idAt(30)
            }

            try await app.hosting(size: Self.size) { table in
                try await Wait.until(notices: [.scroll(of: table)]) {
                    Self.topRow(of: table) == 30
                }
                // The table scrolls back before the window of the rows on
                // screen arrives: wait for the row on top to land.
                try await Wait.until { slot.list?.idAt(30) == key }
                #expect(Self.topRow(of: table) == 30)
            }
        }
    }

    /// The list narrowed anew while the tab was away opens at its top, not
    /// at the row that was on top under the narrowing before.
    @MainActor
    @Test("coming back to a list narrowed anew opens it at its top")
    func remountUnderANewNarrowingOpensAtTheTop() async throws {
        try await ImportListHosting.withApp { list in
            let slot = list.slot
            try await list.hosting(size: Self.size) { table in
                Self.scroll(table, toRow: 30)
                try await Wait.until { slot.place?.drawn.row == 30 }
            }

            // Finish the filter change while the table is away. The new
            // table must read the saved place without a scroll notification.
            slot.setFilterText("release")
            try await Wait.untilAnswered(fake: list.app.line) {
                slot.current?.request.view.filterText == "release"
            }
            try await list.hosting(size: Self.size) { table in
                #expect(Self.topRow(of: table) == 0)
            }
        }
    }

    /// When the person narrows the list again while the table shows it,
    /// the table scrolls to the top, wherever the person had scrolled.
    @MainActor
    @Test(
        "the table scrolls to the top when the person narrows the list it shows"
    )
    func anOpeningPutsItsRowOnTop() async throws {
        try await ImportListHosting.withApp { app in
            let slot = app.slot
            try await app.hosting(size: Self.size) { table in
                Self.scroll(table, toRow: 30)
                try await Wait.until { slot.place?.drawn.row == 30 }
                let content = try #require(table.window?.contentView)

                slot.setFilterText("release")
                try await app.settled(in: try #require(table.window))

                // Until core sends the narrowed list's count, the sidebar
                // shows in place of the table, so the wait looks for the
                // table without failing the test while the table is absent.
                try await Wait.until {
                    slot.current?.request.view.filterText == "release"
                        && SnapshotTestSupport.descendants(of: content)
                            .compactMap { $0 as? ImportCandidateTableView }
                            .first
                            .map { Self.topRow(of: $0) == 0 } ?? false
                }
            }
        }
    }

    @MainActor
    @Test("the rows in view hold their pages")
    func rowsInViewHoldTheirPages() async throws {
        try await ImportListHosting.withApp { app in
            let slot = app.slot
            #expect(slot.list?.idAt(120) == nil)
            try await app.hosting(size: Self.size) { table in
                Self.scroll(table, toRow: 120)
                try await app.settled(in: try #require(table.window))
                #expect(slot.list?.idAt(120) != nil)
            }
        }
    }

    /// Accessibility reads rows off screen, and the table draws them for it.
    /// The list holds one window, which follows the rows on screen, so a row
    /// drawn off screen asks for no page: the rows on screen keep theirs.
    @MainActor
    @Test("a row drawn off screen leaves the window on the rows on screen")
    func rowDrawnOffScreenLeavesTheWindow() async throws {
        try await ImportListHosting.withApp { app in
            let slot = app.slot
            try await app.hosting(size: Self.size) { table in
                try await Self.untilRowsDrawn(table, slot)
                let list = try #require(slot.list)
                let top = list.topPosition
                for row in [100, 150, 199] {
                    _ = table.view(atColumn: 0, row: row, makeIfNecessary: true)
                }
                // An ask for a page starts as a main-actor task that reports
                // its rows to the view before it first waits, so once a task
                // of our own has run behind the reads, every ask they made
                // has reported.
                await Task { @MainActor in }.value
                #expect(list.topPosition == top)
                #expect(list.idAt(0) != nil)
                #expect(list.idAt(150) == nil)
                #expect(Self.topRow(of: table) == 0)
            }
        }
    }

    // MARK: What a delivery redraws

    @MainActor
    @Test("a row added below the view draws no cell")
    func aRowBelowTheViewDrawsNoCell() async throws {
        let source = MutableImportList(
            items: (0..<200).map(Self.candidateItem)
        )
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await Self.loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: Self.size
        ) { table in
            let coordinator = try Self.coordinator(of: table)
            try await Self.untilRowsDrawn(table, slot)
            let drawn = coordinator.cellsShown

            await source.replaceItems(
                (0..<200).map(Self.candidateItem) + [Self.candidateItem(200)]
            )
            try await Wait.untilLaidOut(table) { table.numberOfRows == 201 }
            #expect(coordinator.cellsShown == drawn)
        }
    }

    @MainActor
    @Test("a value changing one row draws that row's cell only")
    func aChangedRowDrawsItsCellOnly() async throws {
        let source = MutableImportList(
            items: (0..<200).map(Self.candidateItem)
        )
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await Self.loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: Self.size
        ) { table in
            let coordinator = try Self.coordinator(of: table)
            try await Self.untilRowsDrawn(table, slot)
            let drawn = coordinator.cellsShown
            var items = (0..<200).map(Self.candidateItem)
            items[2] = Self.candidateItem(2, folderName: "Renamed")

            await source.replaceItems(items)
            try await Wait.untilLaidOut(table) {
                coordinator.cellsShown > drawn
            }
            // Let any further cell the same delivery asks for be drawn.
            try await Wait.until { slot.list?.row(at: 2) == items[2] }
            #expect(coordinator.cellsShown == drawn + 1)
        }
    }
}

extension ImportCandidateTablePlaceTests {
    // MARK: Rows of two heights

    /// A group header is a shorter row than a release's. The row on top is
    /// found by position, a header on top pins itself, and the header of the
    /// group whose last row is on top is still pinned, lifted with that row.
    @MainActor
    @Test("a header is pinned over its group until the group leaves")
    func headerPinnedWhileItsGroupLeaves() async throws {
        let source = MutableImportList(
            items: Self.groupedItems(headersAt: [0, 20])
        )
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await Self.loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: Self.size
        ) { table in
            let coordinator = try Self.coordinator(of: table)
            let clipView = try #require(table.enclosingScrollView?.contentView)
            try await Wait.untilLaidOut(table) {
                table.rect(ofRow: 0).height
                    == ImportCandidateTableLayout.headerRowHeight
                    && table.rect(ofRow: 1).height
                        == ImportCandidateTableLayout.rowHeight
            }

            // The second header is on top: found by position, not by
            // dividing the offset by one height.
            Self.scroll(table, toRow: 20)
            try await Wait.until {
                slot.place?.drawn.row == 20 && slot.list?.row(at: 20) != nil
            }
            #expect(Self.topRow(of: table) == 20)
            #expect(coordinator.pinnedHeader()?.header == Self.header(20))
            #expect(!coordinator.pinnedStrip.isHidden)
            #expect(
                coordinator.pinnedStrip.frame.height
                    == ImportCandidateTableLayout.headerRowHeight
            )

            // The first group's last row is part way off the top: its header
            // is still the one pinned, and the group ends with the row.
            clipView.scroll(
                to: NSPoint(x: 0, y: table.rect(ofRow: 19).minY + 20)
            )
            table.enclosingScrollView?.reflectScrolledClipView(clipView)
            try await Wait.until {
                slot.list?.row(at: 19) != nil
            }
            #expect(Self.topRow(of: table) == 19)
            let pinned = try #require(coordinator.pinnedHeader())
            #expect(pinned.header == Self.header(0))
            #expect(pinned.ends)
            #expect(!coordinator.pinnedStrip.isHidden)
        }
    }

    /// A page landing above the rows in view can turn a release's row into a
    /// header: the rows in view stay where they are on screen.
    @MainActor
    @Test("a row above the view changing height moves nothing in view")
    func heightChangeAboveTheViewKeepsTheViewStill() async throws {
        let source = MutableImportList(
            items: (0..<80).map(Self.candidateItem)
        )
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await Self.loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: Self.size
        ) { table in
            let clipView = try #require(table.enclosingScrollView?.contentView)
            Self.scroll(table, toRow: 30)
            // Wait for the list to hold a window the source sent for the rows
            // on screen, one that starts above them. The window the list held
            // before, from the top of the list, holds row 30 too, but the
            // source moves the window off it as the table reports its rows.
            try await Wait.until {
                guard slot.place?.drawn.row == 30,
                    let answer = source.lastAnswer(),
                    answer.shown.contains(30), answer.start < 29
                else { return false }
                return slot.list?.delivered?.start == answer.start
                    && slot.list?.idAt(30) != nil
            }
            let key = slot.list?.idAt(30)
            let offset = table.rect(ofRow: 30).minY - clipView.bounds.minY
            // The window's first row sits above the rows in view. As the
            // table reports more of its rows on screen, the source starts the
            // window higher, so every later window holds that row too.
            let above = try #require(slot.list?.delivered?.start)

            var items = (0..<80).map(Self.candidateItem)
            items[above] = Self.headerItem(above)
            await source.replaceItems(items)
            // The window holds row 30 again once the new rows land.
            try await Wait.untilLaidOut(table) {
                table.rect(ofRow: above).height
                    == ImportCandidateTableLayout.headerRowHeight
                    && slot.list?.idAt(30) != nil
            }

            #expect(slot.list?.idAt(30) == key)
            #expect(Self.topRow(of: table) == 30)
            let moved = table.rect(ofRow: 30).minY - clipView.bounds.minY
            #expect(abs(moved - offset) < 0.5)
        }
    }
}

extension ImportCandidateTablePlaceTests {
    // MARK: A header's position that becomes a release's

    @MainActor
    @Test("a selected release where a header was shows the selection's tint")
    func aReleaseWhereAHeaderWasShowsItsSelection() async throws {
        try await Self.withHeaderAtRowTwo { table, slot, source in
            await source.replaceItems((0..<80).map(Self.candidateItem))
            try await Self.expectTintOnRowTwo(table, slot)
        }
    }

    /// The list's window can leave the header's row, which draws blank until
    /// the window holds it again, with a release there by then.
    @MainActor
    @Test("a selected release where a header was, once loaded, shows its tint")
    func aReleaseLoadedWhereAHeaderWasShowsItsSelection() async throws {
        try await Self.withHeaderAtRowTwo { table, slot, source in
            let coordinator = try Self.coordinator(of: table)
            let list = try #require(slot.list)
            // The list's window stays around row 60 until the body returns.
            try await list.withPage(containing: 60) {
                await source.replaceItems((0..<80).map(Self.candidateItem))
                try await Wait.untilLaidOut(table) {
                    list.row(at: 2) == nil && coordinator.seenItem(at: 2) == nil
                }
            }
            try await Self.expectTintOnRowTwo(table, slot)
        }
    }

    /// Run `body` with a table of eighty rows that draws a group's header at
    /// row 2 and releases at the others.
    @MainActor
    private static func withHeaderAtRowTwo(
        _ body:
            @MainActor (NSTableView, ImportListSlot, MutableImportList)
            async throws -> Void
    ) async throws {
        var items = (0..<80).map(Self.candidateItem)
        items[2] = headerItem(2)
        let source = MutableImportList(items: items)
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: size
        ) { table in
            try await untilRowsDrawn(table, slot)
            try await body(table, slot, source)
        }
    }

    /// Select the releases at rows 2 and 4 once the table draws them, and
    /// expect the same tint on both, and none on row 5.
    @MainActor
    private static func expectTintOnRowTwo(
        _ table: NSTableView,
        _ slot: ImportListSlot
    ) async throws {
        let coordinator = try coordinator(of: table)
        let keys = [2, 4].map { Data(folderPath($0).utf8) }
        try await Wait.untilLaidOut(table) {
            coordinator.seenItem(at: 2)?.selectionKey == keys[0]
                && coordinator.seenItem(at: 4)?.selectionKey == keys[1]
        }
        slot.selection.select(Set(keys))
        try await Wait.untilLaidOut(table) {
            table.selectedRowIndexes == [2, 4]
        }
        let selected = try background(ofRow: 4, in: table)
        #expect(try background(ofRow: 5, in: table) != selected)
        #expect(try background(ofRow: 2, in: table) == selected)
    }

    /// The colour `row` draws near its trailing edge, past its text.
    @MainActor
    private static func background(
        ofRow row: Int,
        in table: NSTableView
    ) throws -> NSColor {
        let rowView = try #require(
            table.rowView(atRow: row, makeIfNecessary: false)
        )
        return try SnapshotTestSupport.colour(
            in: SnapshotTestSupport.bitmap(of: rowView),
            across: 0.95
        )
    }
}

extension ImportCandidateTablePlaceTests {
    // MARK: No animation

    /// A row that changes height, and each row it moves, is drawn at its
    /// final place and size by the time the table has the new heights.
    @MainActor
    @Test("a row changing height animates no row")
    func aHeightChangeAnimatesNoRow() async throws {
        let source = MutableImportList(
            items: (0..<80).map(Self.candidateItem)
        )
        let store = ImportStore()
        let uiStore = UiStore()
        let slot = try await Self.loadedSlot(source, store, uiStore)
        try await ImportListHosting.withList(
            store: store,
            slot: slot,
            uiStore: uiStore,
            size: Self.size
        ) { table in
            try await Self.untilRowsDrawn(table, slot)

            var items = (0..<80).map(Self.candidateItem)
            items[2] = Self.headerItem(2)
            await source.replaceItems(items)
            try await Wait.untilLaidOut(table) {
                table.rect(ofRow: 2).height
                    == ImportCandidateTableLayout.headerRowHeight
            }

            Self.expectRowsAtTheirPlaces(table)
        }
    }

    /// A row view the table is animating is not yet at the row's rectangle,
    /// or its layer runs an animation.
    @MainActor
    private static func expectRowsAtTheirPlaces(_ table: NSTableView) {
        var checked = 0
        table.enumerateAvailableRowViews { rowView, row in
            checked += 1
            #expect(rowView.frame == table.rect(ofRow: row), "row \(row)")
            #expect(
                rowView.layer?.animationKeys() ?? [] == [],
                "row \(row)"
            )
        }
        #expect(checked > 3)
    }
}

// MARK: - Fixtures

extension ImportCandidateTablePlaceTests {
    static let size = NSSize(width: 460, height: 600)

    /// A slot over `source` whose source has delivered its first window.
    @MainActor
    private static func loadedSlot(
        _ source: MutableImportList,
        _ store: ImportStore,
        _ uiStore: UiStore
    ) async throws -> ImportListSlot {
        let slot = ImportListSlot(
            importStore: store,
            uiStore: uiStore,
            selection: ImportSelection(),
            defaults: ScratchDefaults(),
            makeHandle: { source.handle }
        )
        slot.startLoad()
        try await Wait.until { slot.list?.idAt(0) != nil }
        return slot
    }

    /// Put `row` at the top of the table, as a person's scroll does.
    @MainActor
    static func scroll(_ table: NSTableView, toRow row: Int) {
        guard let scrollView = table.enclosingScrollView else {
            Issue.record("the table is not in a scroll view")
            return
        }
        scrollView.contentView.scroll(to: table.rect(ofRow: row).origin)
        scrollView.reflectScrolledClipView(scrollView.contentView)
    }

    /// Return once each row the table has made a cell for draws its entry.
    /// The table opens on the rows of the list's first window and asks for
    /// the rows it shows, and each delivery that brings one draws its cell:
    /// a count of the cells drawn is a baseline only after the last of them.
    @MainActor
    private static func untilRowsDrawn(
        _ table: NSTableView,
        _ slot: ImportListSlot
    ) async throws {
        try await Wait.untilLaidOut(table) {
            let made = table.rows(in: table.preparedContentRect)
            guard made.length > 0 else { return false }
            return (made.location..<(made.location + made.length))
                .allSatisfy { row in
                    let cell =
                        table.view(
                            atColumn: 0,
                            row: row,
                            makeIfNecessary: false
                        ) as? ImportListEntryCell
                    guard let item = slot.list?.row(at: row) else {
                        return false
                    }
                    return cell?.shownItem == item
                }
        }
    }

    /// The row under the table's top edge.
    @MainActor
    static func topRow(of table: NSTableView) -> Int? {
        guard let clipView = table.enclosingScrollView?.contentView else {
            return nil
        }
        return table.row(at: NSPoint(x: 0, y: clipView.bounds.minY))
    }

    private static func folderPath(_ index: Int) -> String {
        "/library/release-\(index)"
    }

    private static func stableKey(_ index: Int) -> String {
        candidateItem(index).id
    }

    @MainActor
    static func coordinator(
        of table: NSTableView
    ) throws -> ImportCandidateTableCoordinator {
        try #require(table.delegate as? ImportCandidateTableCoordinator)
    }

    private static func candidateItem(_ index: Int) -> BridgeImportListItem {
        candidateItem(index, folderName: "Release \(index)")
    }

    /// The header row of the group at `index`.
    private static func headerItem(_ index: Int) -> BridgeImportListItem {
        .groupHeader(header: header(index))
    }

    /// The header of the group at `index`.
    private static func header(_ index: Int) -> BridgeImportGroupHeader {
        PreviewData.groupHeader(
            key: BridgeFolderReleaseDecisionKey(
                watchedFolderPath: Data("/library".utf8),
                relativeFolder: Data("Group \(index)".utf8)
            ),
            name: "Group \(index)",
            entryCount: 19
        )
    }

    /// Ninety rows with a group header at each of `headersAt`, each row after
    /// one listed under the last.
    private static func groupedItems(
        headersAt: [Int]
    ) -> [BridgeImportListItem] {
        (0..<90)
            .map { index in
                if headersAt.contains(index) {
                    return headerItem(index)
                }
                let header = headersAt.last { $0 < index }
                // A member ends its group where the next header or the list's
                // end comes.
                return candidateItem(
                    index,
                    folderName: "Release \(index)",
                    group: header.map {
                        BridgeImportGroupMember(
                            header: Self.header($0),
                            last: headersAt.contains(index + 1) || index == 89
                        )
                    }
                )
            }
    }

    private static func candidateItem(
        _ index: Int,
        folderName: String,
        group: BridgeImportGroupMember? = nil
    ) -> BridgeImportListItem {
        PreviewData.candidateItem(
            BridgeTriageRow(
                candidateKey: Data(folderPath(index).utf8),
                folderName: folderName,
                watchedFolderPath: Data("/library".utf8),
                actionable: true,
                placement: .skipped,
                live: PreviewData.triageLive([]),
                cover: nil,
                importStatus: nil,
                metadataProvenance: nil,
                reading: .unidentified
            ),
            group: group
        )
    }
}
