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
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the first release to be selected") {
                table.selectedRowIndexes == [0]
            }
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
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the first release to be selected") {
                table.selectedRowIndexes == [0]
            }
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
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the first release to be selected") {
                table.selectedRowIndexes == [0]
            }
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
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the first release to be selected") {
                table.selectedRowIndexes == [0]
            }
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

    func open(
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
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try await body(run, table)
            }
        }
    }

    /// The keys of the selection core has last been told.
    func lastSelection(_ run: HarnessWindow) -> Set<Data> {
        Set(run.handle.fakeImport.list.selectionWrites.all.last ?? [])
    }

    /// Takes the release at `index` out of the list.
    func takeOut(_ index: Int, _ run: HarnessWindow) throws {
        shown.change { $0.removeAll { $0.selectionKey == keys[index] } }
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
        let picked: Int?
        if let held = releases.firstIndex(where: { $0.key == from.first }) {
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
