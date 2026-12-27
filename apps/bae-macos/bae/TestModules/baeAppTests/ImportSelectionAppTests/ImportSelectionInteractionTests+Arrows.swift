import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The arrow keys move from the release the person picked last, wherever the
/// list is scrolled.
extension ImportSelectionInteractionTests {
    @Test("Down moves from the picked release once its row has scrolled away")
    func anArrowAfterTheRowScrollsAwayMovesFromIt() async throws {
        let list = ArrowList(releases: 200)
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            table.scrollRowToVisible(150)
            try await run.settled("the first row to leave the window") {
                table.selectedRowIndexes.isEmpty
            }

            try run.key(.downArrow)
            try await run.settled("the second release to be selected") {
                table.selectedRowIndexes == [1]
            }
            #expect(table.visibleRect.contains(table.rect(ofRow: 1)))
            #expect(list.lastSelection(run) == [list.keys[1]])
        }
    }

    @Test("Up shows the release it picks below the pinned group header")
    func anArrowUpEndsBelowThePinnedHeader() async throws {
        let list = ArrowList(releases: 60, grouped: true)
        try await list.open { run, table in
            // Row 0 is the group's header, so release `n` is at row `n`. Row
            // 5 starts right below the pinned header, which covers row 4.
            let scrollView = try #require(table.enclosingScrollView)
            let clip = scrollView.contentView
            let header = ImportCandidateTableLayout.headerRowHeight
            clip.scroll(
                to: NSPoint(x: 0, y: table.rect(ofRow: 5).minY - header)
            )
            scrollView.reflectScrolledClipView(clip)
            try await run.settled()
            try HostedInput.click(row: 5, in: table)
            try await run.settled("the release to be selected") {
                table.selectedRowIndexes == [5]
            }

            let over = try await run.overBudget(
                .importList(.selectPreviousRow),
                settling: "the release above to be selected",
                until: { table.selectedRowIndexes == [4] }
            ) {
                try run.key(.upArrow)
            }
            #expect(run.calls("importList.releaseBeside").count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(table.rect(ofRow: 4).minY >= clip.bounds.minY + header)
            #expect(table.rect(ofRow: 4).maxY <= clip.bounds.maxY)
        }
    }

    @Test("A held arrow key moves one release for each of core's answers")
    func aHeldArrowMovesOneReleaseForEachAnswer() async throws {
        let list = ArrowList(releases: 5)
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            run.app.line.hold(call: "importList.releaseBeside")

            for _ in 0..<3 {
                try run.key(.downArrow)
            }
            try await run.settled()
            #expect(run.calls("importList.releaseBeside").count == 1)
            #expect(table.selectedRowIndexes == [0])

            try #require(
                run.app.line.handOnHeld(call: "importList.releaseBeside")
            )
            try await run.settled("the second release to be selected") {
                table.selectedRowIndexes == [1]
            }
            try #require(
                run.app.line.handOnHeld(call: "importList.releaseBeside")
            )
            try await run.settled("the third release to be selected") {
                table.selectedRowIndexes == [2]
            }
            let reads = run.calls("importList.releaseBeside")
            #expect(reads.count == 2)
            #expect(
                reads.last?
                    .contains(list.keys[1].base64EncodedString()) == true
            )
        }
    }

    @Test("Shift with an arrow key back takes out the release it leaves")
    func aShiftArrowBackTakesOutTheReleaseItLeaves() async throws {
        let list = ArrowList(releases: 5)
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            for rows in [0...1, 0...2] {
                try run.key(.downArrow, modifiers: .shift)
                try await run.settled("the range to grow") {
                    table.selectedRowIndexes == IndexSet(rows)
                }
            }

            try run.key(.upArrow, modifiers: .shift)
            try await run.settled("the range to shrink") {
                table.selectedRowIndexes == [0, 1]
            }
            #expect(list.lastSelection(run) == Set(list.keys[0...1]))
        }
    }

    @Test("Shift with an arrow key keeps a selected release that left the list")
    func aShiftArrowKeepsASelectedReleaseThatLeftTheList() async throws {
        let list = ArrowList(releases: 3)
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            for rows in [0...1, 0...2] {
                try run.key(.downArrow, modifiers: .shift)
                try await run.settled("the range to grow") {
                    table.selectedRowIndexes == IndexSet(rows)
                }
            }
            try list.takeOut(2, run)
            try await run.settled("the third release to leave the list") {
                table.numberOfRows == 2
            }

            try run.key(.downArrow, modifiers: .shift)
            try await run.settled("core to answer the press") {
                run.calls("importList.extendBeside").count == 3
            }
            #expect(list.lastSelection(run) == Set(list.keys))
        }
    }

    @Test(
        "A held arrow with Shift extends one release for each of core's answers"
    )
    func aHeldShiftArrowExtendsOneReleaseForEachAnsweredRead() async throws {
        let list = ArrowList(releases: 5)
        let extend = "importList.extendBeside"
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            run.app.line.hold(call: extend)

            for _ in 0..<3 {
                try run.key(.downArrow, modifiers: .shift)
            }
            try await run.settled()
            #expect(run.calls(extend).count == 1)
            #expect(table.selectedRowIndexes == [0])

            let over = try await run.overBudget(
                .importList(.shiftArrowRow),
                settling: "the range to reach the second release",
                until: { table.selectedRowIndexes == [0, 1] }
            ) {
                try #require(run.app.line.handOnHeld(call: extend))
            }
            try #require(run.app.line.handOnHeld(call: extend))
            try await run.settled("the range to reach the third release") {
                table.selectedRowIndexes == [0, 1, 2]
            }
            #expect(run.calls(extend).count == 2)
            #expect(list.lastSelection(run) == Set(list.keys[0...2]))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Shift with an arrow key selects the range its own read answered")
    func aShiftArrowSelectsTheRangeItsOwnReadAnswered() async throws {
        let list = ArrowList(releases: 5)
        let extend = "importList.extendBeside"
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            try run.key(.downArrow, modifiers: .shift)
            try await run.settled("the range to grow") {
                table.selectedRowIndexes == [0, 1]
            }
            run.app.line.hold(call: extend)
            try run.key(.downArrow, modifiers: .shift)
            try await run.settled()

            list.answerExtensionsFromTheRowsShownNow(run)
            try list.takeOut(2, run)
            try await run.settled("the third release to leave the list") {
                table.numberOfRows == 4
            }
            let over = try await run.overBudget(
                .importList(.shiftArrowRow),
                settling: "the range the read picked to be selected",
                until: {
                    list.lastSelection(run) == Set(list.keys[0...2])
                }
            ) {
                try #require(run.app.line.handOnHeld(call: extend))
            }
            // The list no longer shows the third release, so the range's two
            // other rows show selected.
            #expect(table.selectedRowIndexes == [0, 1])
            #expect(run.calls(extend).count == 2)
            #expect(run.calls("importList.releaseBeside").isEmpty)
            #expect(run.calls("importList.keysBetween").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click while core reads drops the arrow key that waits")
    func aPressOfARowDropsTheArrowThatWaits() async throws {
        let list = ArrowList(releases: 5)
        let beside = "importList.releaseBeside"
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            run.app.line.hold(call: beside)
            try run.key(.downArrow)
            try run.key(.downArrow)
            try await run.settled()

            let over = try await run.overBudget(
                .importList(.selectRow),
                settling: "the clicked release to be selected",
                until: { table.selectedRowIndexes == [4] }
            ) {
                try HostedInput.click(row: 4, in: table)
            }
            #expect(!run.app.line.waitingCalls.contains { $0.name == beside })
            #expect(table.selectedRowIndexes == [4])
            #expect(list.lastSelection(run) == [list.keys[4]])
            #expect(run.calls(beside).count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click while core reads drops the typed search")
    func aClickDropsTheTypedSearch() async throws {
        let list = ArrowList(releases: 5)
        let typed = "importList.releaseTyped"
        try await list.open(takesKey: false) { run, table in
            try await list.click(row: 0, run, table)
            run.app.line.hold(call: typed)
            try HostedInput.type("r", in: run.window)
            try await run.settled()

            let over = try await run.overBudget(
                .importList(.selectRow),
                settling: "the clicked release to be selected",
                until: { table.selectedRowIndexes == [4] }
            ) {
                try HostedInput.click(row: 4, in: table)
            }
            #expect(!run.app.line.waitingCalls.contains { $0.name == typed })
            #expect(table.selectedRowIndexes == [4])
            #expect(list.lastSelection(run) == [list.keys[4]])
            #expect(run.calls(typed).count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Letters that wait for an arrow search below the release it picks")
    func lettersThatWaitForAnArrowSearchBelowItsRelease() async throws {
        let list = ArrowList(releases: 5)
        let beside = "importList.releaseBeside"
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            run.app.line.hold(call: beside)
            try run.key(.downArrow)
            try HostedInput.type("re", in: run.window)
            try await run.settled()

            let over = try await run.overBudget(
                .importList(.selectNextRow),
                settling: "the third release to be selected",
                until: { table.selectedRowIndexes == [2] }
            ) {
                try #require(run.app.line.handOnHeld(call: beside))
            }
            let request = try run.importRequest()
            let from = [list.keys[1].base64EncodedString()]
            #expect(
                run.calls("importList.releaseTyped")
                    == ["\(request), \(from), re, false"]
            )
            #expect(list.lastSelection(run) == [list.keys[2]])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Letters typed after a pause search below the release selected")
    func lettersTypedAfterAPauseSearchBelowTheSelectedRelease() async throws {
        let list = ArrowList(releases: 5)
        let beside = "importList.releaseBeside"
        let typed = "importList.releaseTyped"
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            let beforeThePause = ProcessInfo.processInfo.systemUptime - 60
            try HostedInput.type("r", in: run.window, at: beforeThePause)
            try await run.settled("the typed release to be selected") {
                table.selectedRowIndexes == [1]
            }
            try run.key(.downArrow)
            try await run.settled("the release below to be selected") {
                table.selectedRowIndexes == [2]
            }
            // Up comes back to the release the first letters found. The next
            // letters' first one waits behind it until the second replaces it.
            run.app.line.hold(call: beside)
            try run.key(.upArrow)
            try HostedInput.type("re", in: run.window)
            try await run.settled()

            let over = try await run.overBudget(
                .importList(.selectNextRow),
                settling: "the letters to be searched",
                until: { run.calls(typed).count == 2 }
            ) {
                try #require(run.app.line.handOnHeld(call: beside))
            }
            let request = try run.importRequest()
            let from = [list.keys[1].base64EncodedString()]
            #expect(run.calls(typed).last == "\(request), \(from), re, false")
            #expect(table.selectedRowIndexes == [2])
            #expect(list.lastSelection(run) == [list.keys[2]])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Command-A while core reads drops the arrow key that waits")
    func selectAllDropsTheArrowOnItsWay() async throws {
        let list = ArrowList(releases: 200)
        let beside = "importList.releaseBeside"
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            run.app.line.hold(call: beside)
            try run.key(.downArrow)
            try run.key(.downArrow)
            try await run.settled()

            let over = try await run.overBudget(
                .importList(.selectAll),
                settling: "Select All to highlight the loaded rows",
                until: { table.selectedRowIndexes.contains(1) }
            ) {
                try run.key(.a, modifiers: .command)
            }
            #expect(!run.app.line.waitingCalls.contains { $0.name == beside })
            #expect(list.lastSelection(run) == Set(list.keys))
            #expect(table.selectedRowIndexes.contains(1))
            #expect(run.calls(beside).count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Down after Select All moves from the last selected release")
    func anArrowAfterSelectAllMovesFromTheEndOfTheSelection() async throws {
        try await arrowAfterSelectAll(
            .downArrow,
            .selectNextRow,
            picks: 2,
            upward: false
        )
    }

    @Test("Up after Select All moves from the first selected release")
    func anUpArrowAfterSelectAllMovesFromTheStartOfTheSelection()
        async throws
    {
        try await arrowAfterSelectAll(
            .upArrow,
            .selectPreviousRow,
            picks: 0,
            upward: true
        )
    }

    /// Selects three releases with Select All, then presses `key`, which
    /// picks the release at `picks`.
    private func arrowAfterSelectAll(
        _ key: HostedInput.Key,
        _ interaction: ImportListInteraction,
        picks: Int,
        upward: Bool
    ) async throws {
        let list = ArrowList(releases: 3)
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            try run.key(.a, modifiers: .command)
            try await run.settled("every release to be selected") {
                table.selectedRowIndexes == [0, 1, 2]
            }

            let over = try await run.overBudget(
                .importList(interaction),
                settling: "one release to be selected",
                until: { table.selectedRowIndexes == [picks] }
            ) {
                try run.key(key)
            }
            let request = try run.importRequest()
            let from = list.keys.map { $0.base64EncodedString() }
            #expect(
                run.calls("importList.releaseBeside")
                    == ["\(request), \(from), 0, \(upward)"]
            )
            #expect(list.lastSelection(run) == [list.keys[picks]])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The key comes before the window draws the release that arrived above
    /// the picked one.
    @Test("Down moves from the picked release when a release arrives above it")
    func anArrowMovesFromThePickedReleaseWhenARowArrivesAboveIt()
        async throws
    {
        let list = ArrowList(releases: 3)
        try await list.open { run, table in
            try await list.click(row: 1, run, table)

            let over = try await run.overBudget(
                .importList(.selectNextRow),
                settling: "the third release to be selected",
                until: { table.selectedRowIndexes == [3] }
            ) {
                try list.addOnTop("Release 004", run)
                try run.key(.downArrow)
            }
            let request = try run.importRequest()
            let from = [list.keys[1].base64EncodedString()]
            #expect(
                run.calls("importList.releaseBeside")
                    == ["\(request), \(from), 0, false"]
            )
            #expect(list.lastSelection(run) == [list.keys[2]])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Down picks the first release in view once the picked one is gone")
    func anArrowWithThePickedReleaseGonePicksTheFirstInView() async throws {
        let list = ArrowList(releases: 200)
        try await list.open { run, table in
            try await list.click(row: 0, run, table)
            try list.takeOut(0, run)
            try await run.settled("the picked release to leave the list") {
                table.numberOfRows == 199
            }
            let scrollView = try #require(table.enclosingScrollView)
            let clip = scrollView.contentView
            clip.scroll(to: NSPoint(x: 0, y: table.rect(ofRow: 5).minY))
            scrollView.reflectScrolledClipView(clip)
            try await run.settled()

            let over = try await run.overBudget(
                .importList(.selectNextRow),
                settling: "the first release in view to be selected",
                until: { table.selectedRowIndexes == [5] }
            ) {
                try run.key(.downArrow)
            }
            let request = try run.importRequest()
            let from = [list.keys[0].base64EncodedString()]
            #expect(
                run.calls("importList.releaseBeside")
                    == ["\(request), \(from), 5, false"]
            )
            #expect(list.lastSelection(run) == [list.keys[6]])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A selected folder stays selected when its import moves it away")
    func selectedFolderStaysSelectedThroughItsImport() async throws {
        let list = ArrowList(releases: 3)
        try await list.open(takesKey: false) { run, table in
            try await list.click(row: 1, run, table)

            try list.takeOut(1, run)
            try await run.settled("the second release to leave the list") {
                table.numberOfRows == 2
            }
            #expect(try !run.lists("Release 002"))
            #expect(table.selectedRowIndexes.isEmpty)
            #expect(list.lastSelection(run) == [list.keys[1]])
        }
    }

    @Test(
        "Another folder's lookup does not redraw the pane of two selected folders"
    )
    func aLookupForAnotherFolderRendersNoPane() async throws {
        let list = ArrowList(releases: 3)
        try await list.open(takesKey: false) { run, table in
            try await list.click(row: 0, run, table)
            try HostedInput.click(row: 1, in: table, modifiers: .command)
            try await run.settled("two releases to be selected") {
                table.selectedRowIndexes == [0, 1]
            }
            #expect(try run.lists("2 selected"))
            try await run.settled()
            let drawn = try run.viewWork.bodies(of: "MacImportBulk")

            try list.startLookup(2, run)
            try await run.settled()
            #expect(try run.viewWork.bodies(of: "MacImportBulk") == drawn)
            let queued = try run.nodes()
                .contains { run.words($0).contains("Queued to identify") }
            #expect(queued)
        }
    }
}

/// A test asked for the lookup of a row that shows no release.
private struct RowIsNotARelease: Error {
    let index: Int
}

/// A list of releases, in one folder group under its header when `grouped`,
/// over a fake core that answers as core does about the releases the list
/// shows now.
@MainActor
private struct ArrowList {
    /// The releases' keys, in list order.
    let keys: [Data]
    private let items: [BridgeImportListItem]
    /// The rows the list shows now.
    private let shown: Recorded<[BridgeImportListItem]>
    private let grouped: Bool

    init(releases: Int, grouped: Bool = false) {
        let titles = (1...releases).map { String(format: "Release %03d", $0) }
        keys = titles.map { ImportListFixture.key(for: $0) }
        let header = PreviewData.groupHeader(
            key: BridgeFolderReleaseDecisionKey(
                watchedFolderPath: Data("/imports".utf8),
                relativeFolder: Data("Folder group".utf8)
            ),
            name: "Folder group",
            expanded: true,
            entryCount: UInt32(releases),
            showsNoMember: false
        )
        let members = titles.enumerated()
            .map { index, title in
                ImportListFixture.item(
                    title,
                    group: grouped
                        ? .init(header: header, last: index == releases - 1)
                        : nil
                )
            }
        items = grouped ? [.groupHeader(header: header)] + members : members
        shown = Recorded(items)
        self.grouped = grouped
    }

    /// Opens the list and runs `body`: in a key focus scope, which the keys
    /// sent through the application need, unless `takesKey` is false, and
    /// then in a window that never takes the key focus.
    func open(
        takesKey: Bool = true,
        _ body: (HarnessWindow, ImportCandidateTableView) async throws -> Void
    ) async throws {
        let shown = shown
        let grouped = grouped
        let fixture = FakeImportList.Fixture(
            summary: .init(hasWatchedFolders: true, hasGroups: grouped),
            entries: [],
            pages: true,
            list: { _ in Self.answer(shown.value) },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
        let prepare = { (fake: FakeImport) in
            fake.list.allKeys.change {
                $0 = { _ in shown.value.compactMap(\.selectionKey) }
            }
            fake.list.selectionSummary.change {
                $0 = { selected in
                    .init(
                        count: UInt64(selected.count),
                        single: nil,
                        offers: []
                    )
                }
            }
            fake.list.releaseBesideAnswer.change {
                $0 = { _, from, top, upward in
                    Self.beside(shown.value, from, Int(top), upward)
                }
            }
            fake.list.extendBesideAnswer.change {
                $0 = { _, from, anchor, top, upward in
                    Self.extend(shown.value, from, anchor, Int(top), upward)
                }
            }
            fake.list.releaseTypedAnswer.change {
                $0 = { _, from, typed, keepsSelected in
                    Self.named(shown.value, from, typed, keepsSelected)
                }
            }
        }
        try await ImportListFixture.open(
            takesKey: takesKey,
            answers: fixture,
            prepare: prepare
        ) {
            run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocusIfWindowTakesKey {
                try #require(HostedInput.focus(table, in: run.window))
                try await body(run, table)
            }
        }
    }

    /// Clicks the row at `row` and waits until the table highlights it alone.
    func click(
        row: Int,
        _ run: HarnessWindow,
        _ table: ImportCandidateTableView
    ) async throws {
        try HostedInput.click(row: row, in: table)
        try await run.settled("the clicked release to be selected") {
            table.selectedRowIndexes == [row]
        }
    }

    /// The keys of the selection core has last been told.
    func lastSelection(_ run: HarnessWindow) -> Set<Data> {
        Set(run.handle.fakeImport.list.selectionWrites.all.last ?? [])
    }

    /// Takes the release at `index` out of the list.
    func takeOut(_ index: Int, _ run: HarnessWindow) throws {
        shown.change { $0.removeAll { $0.selectionKey == keys[index] } }
        try publish(run)
    }

    /// Adds the release `title` at the top of the list.
    func addOnTop(_ title: String, _ run: HarnessWindow) throws {
        shown.change { $0.insert(ImportListFixture.item(title), at: 0) }
        try publish(run)
    }

    /// Queues the lookup of the release at `index`, in a list with no group.
    func startLookup(_ index: Int, _ run: HarnessWindow) throws {
        try shown.change { rows in
            guard case .candidate(let key, var row, let group) = rows[index]
            else { throw RowIsNotARelease(index: index) }
            row.live.identifying = .queued
            rows[index] = .candidate(stableKey: key, row: row, group: group)
        }
        try publish(run)
    }

    /// Makes core answer the Shift presses it has not answered yet from the
    /// rows shown now, as a read made before the list changes does.
    func answerExtensionsFromTheRowsShownNow(_ run: HarnessWindow) {
        let rows = shown.value
        run.handle.fakeImport.list.extendBesideAnswer.change {
            $0 = { _, from, anchor, top, upward in
                Self.extend(rows, from, anchor, Int(top), upward)
            }
        }
    }

    private func publish(_ run: HarnessWindow) throws {
        let request = try run.importRequest()
        run.handle.fakeImport.list.publish(
            Self.answer(shown.value),
            for: request
        )
    }

    private nonisolated static func answer(_ rows: [BridgeImportListItem])
        -> FakeImportList.Answer
    {
        let releases = UInt32(rows.compactMap(\.selectionKey).count)
        return .init(
            rows: rows,
            count: .init(
                rows: UInt64(rows.count),
                narrowed: nil,
                tabs: .init(pending: releases, done: 0, skipped: 0)
            )
        )
    }

    /// The release `beside` answers, the releases from `anchor` to it, and
    /// the release of `from` outside them.
    private nonisolated static func extend(
        _ rows: [BridgeImportListItem],
        _ from: [Data],
        _ anchor: Data?,
        _ top: Int,
        _ upward: Bool
    ) -> BridgeImportListExtension? {
        guard let release = beside(rows, from, top, upward) else { return nil }
        let listed = rows.compactMap(\.selectionKey)
        guard let reached = listed.firstIndex(of: release.candidateKey)
        else { return nil }
        let held = anchor.flatMap { listed.firstIndex(of: $0) }
        let start = held ?? reached
        let range = Array(listed[min(start, reached)...max(start, reached)])
        let cursor =
            from.count == 1 && held != nil
            ? from.first { listed.contains($0) } : nil
        return .init(
            release: release,
            range: range,
            left: cursor.flatMap { range.contains($0) ? nil : $0 }
        )
    }

    /// The first release whose folder name starts with `typed`, from below the
    /// first release of `from`, or from it when `keepsSelected`, going back to
    /// the top after the last.
    private nonisolated static func named(
        _ rows: [BridgeImportListItem],
        _ from: [Data],
        _ typed: String,
        _ keepsSelected: Bool
    ) -> BridgeImportListRelease? {
        let releases = rows.enumerated()
            .compactMap { position, item in
                guard case .candidate(_, let row, _) = item else {
                    return nil as (position: Int, row: BridgeTriageRow)?
                }
                return (position, row)
            }
        let held = releases.firstIndex { from.contains($0.row.candidateKey) }
        let start = held.map { keepsSelected ? $0 : $0 + 1 } ?? 0
        let prefix = typed.lowercased()
        return (releases[start...] + releases[..<start])
            .first { $0.row.folderName.lowercased().hasPrefix(prefix) }
            .map {
                .init(
                    candidateKey: $0.row.candidateKey,
                    position: UInt64($0.position)
                )
            }
    }

    private nonisolated static func beside(
        _ rows: [BridgeImportListItem],
        _ from: [Data],
        _ top: Int,
        _ upward: Bool
    ) -> BridgeImportListRelease? {
        let releases = rows.enumerated()
            .compactMap { position, item in
                item.selectionKey.map { (position: position, key: $0) }
            }
        // With several releases to move from, core moves from the last in the
        // list going down and from the first going up.
        let moving = releases.indices.filter {
            from.contains(releases[$0].key)
        }
        let picked: Int?
        if let held = upward ? moving.first : moving.last {
            picked =
                upward ? max(held - 1, 0) : min(held + 1, releases.count - 1)
        }
        else {
            picked = releases.firstIndex { $0.position >= top }
        }
        return picked.map {
            .init(
                candidateKey: releases[$0].key,
                position: UInt64(releases[$0].position)
            )
        }
    }
}
