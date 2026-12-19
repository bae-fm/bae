import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ImportWindow
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Selection in the import list")
struct ImportSelectionInteractionTests {
    @Test("Command-A selects Found's rows beyond the loaded window")
    func selectsAll() async throws {
        let titles = (1...200).map { String(format: "Release %03d", $0) }
        let keys = titles.map { ImportListFixture.key(for: $0) }
        let rows = titles.prefix(32).map { ImportListFixture.item($0) }
        let fixture = FakeImportList.Fixture(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [.init(filter: .all, count: 200, selectable: true)],
            list: { _ in
                .init(
                    rows: rows,
                    count: .init(
                        rows: 200,
                        narrowed: nil,
                        tabs: .init(pending: 200, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
        let prepare = { (fake: FakeImport) in
            fake.list.allKeys.change { $0 = { _ in keys } }
            fake.list.selectionSummary.change {
                $0 = { _ in .init(count: 200, single: nil, offers: []) }
            }
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            let table = try Self.table(in: run)
            let list = run.handle.fakeImport.list
            let request = try #require(list.countRequests.all.last)
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                let over = try await run.overBudget(
                    .importList(.selectAll),
                    settling: "Select All to highlight the loaded rows",
                    until: { table.selectedRowIndexes.contains(0) }
                ) {
                    try run.key(.a, modifiers: .command)
                }
                #expect(try run.lists("200 selected"))
                #expect(run.calls("importList.keys") == ["\(request)"])
                #expect(list.selectionWrites.all == [keys])
                #expect(!table.selectedRowIndexes.contains(199))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    static func table(in run: HarnessWindow) throws -> ImportCandidateTableView
    {
        let content = try #require(run.window.contentView)
        return try #require(
            content.firstDescendant(ofType: ImportCandidateTableView.self)
        )
    }
}
