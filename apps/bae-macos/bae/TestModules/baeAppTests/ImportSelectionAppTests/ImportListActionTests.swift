import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Commands on import list rows")
struct ImportListActionTests {
    func selectBothRows(in run: HarnessWindow) async throws {
        let table = try ImportListFixture.table(in: run)
        try await run.withKeyFocus {
            try #require(HostedInput.focus(table, in: run.window))
            try run.key(.a, modifiers: .command)
            try await run.settled("the two rows to be selected") {
                table.selectedRowIndexes == [0, 1]
            }
        }
    }

    /// Opens the first row's menu, in the case's key focus scope: the menu
    /// takes the Mac's key focus.
    static func openFirstRowMenu(
        containing command: String,
        in run: HarnessWindow
    )
        async throws
    {
        try run.rightClick(row: 0, in: ImportListFixture.table(in: run))
        try await run.settled("the row's menu to open") {
            OpenMenu.line(command) != nil
        }
    }

    static func fixture(
        for tab: BridgeTriageTab,
        current: Recorded<FakeImportList.Answer>
    ) -> FakeImportList.Fixture {
        .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { request in
                let answer = current.value
                guard request.view.tab == tab else {
                    return .init(
                        rows: [],
                        count: .init(
                            rows: 0,
                            narrowed: nil,
                            tabs: answer.count.tabs
                        )
                    )
                }
                return answer
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }

    static func answer(
        rows: [BridgeImportListItem],
        pending: UInt32,
        done: UInt32 = 0,
        skipped: UInt32
    ) -> FakeImportList.Answer {
        .init(
            rows: rows,
            count: .init(
                rows: UInt64(rows.count),
                narrowed: nil,
                tabs: .init(pending: pending, done: done, skipped: skipped)
            )
        )
    }

    nonisolated static var unexpectedAction: BridgeError {
        .Diagnostic(
            category: .internal,
            detail: "Unexpected import list action."
        )
    }
}
