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
@testable import baeWorkBudgets

@MainActor
@Suite("Commands on import list rows")
struct ImportListActionTests {
    @Test("A broken combined row offers to keep its folders separate")
    func separatesBrokenRow() async throws {
        let combined = "Combined folder"
        let key = ImportListFixture.key(for: combined)
        let current = Recorded(
            answer(
                rows: [broken(combined, separable: true)],
                pending: 0,
                skipped: 1
            )
        )
        let separated = answer(
            rows: [broken("Folder 01"), broken("Folder 02")],
            pending: 0,
            skipped: 2
        )
        let fixture = fixture(for: .skipped, current: current)
        let prepare = { (fake: FakeImport) in
            let list = fake.list
            fake.separate.change {
                $0 = { requested in
                    guard requested == key,
                        let request = list.countRequests.all.last,
                        request.view.tab == .skipped
                    else {
                        throw Self.unexpectedAction
                    }
                    current.change { $0 = separated }
                    list.publish(separated, for: request)
                }
            }
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            try run.press("Skipped, 1", as: .tab)
            try await run.settled("the skipped row to load")
            let command = "Keep as separate releases"
            // The row's menu takes the Mac's key focus for its life.
            let over = try await run.withKeyFocus {
                try await openFirstRowMenu(containing: command, in: run)
                return try await run.overBudget(
                    .importList(.separateRow),
                    settling: "the separate rows to arrive",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try OpenMenu.press(command)
                }
            }
            #expect(try !run.lists(combined))
            #expect(try run.lists("Folder 01"))
            #expect(try run.lists("Folder 02"))
            #expect(try run.element(named: "Skipped, 2", as: .tab) != nil)
            #expect(
                run.calls("import.separateCandidate") == [
                    key.base64EncodedString()
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    func selectBothRows(in run: HarnessWindow) async throws {
        let table = try ImportSelectionInteractionTests.table(in: run)
        try await run.withKeyFocus {
            try #require(HostedInput.focus(table, in: run.window))
            try run.key(.a, modifiers: .command)
            // The app can look settled before core answers the keys of the
            // select-all, so the wait is for the table's selection to change.
            try await run.settled("the select-all to be answered")
            try await Wait.until(
                "the two rows to be selected",
                notices: [
                    Wait.Notice(
                        NSTableView.selectionDidChangeNotification,
                        of: table
                    )
                ]
            ) {
                table.selectedRowIndexes == [0, 1]
            }
        }
    }

    /// Opens the first row's menu, in the case's key focus scope: the menu
    /// takes the Mac's key focus.
    private func openFirstRowMenu(
        containing command: String,
        in run: HarnessWindow
    )
        async throws
    {
        let table = try ImportSelectionInteractionTests.table(in: run)
        let bounds = table.rect(ofRow: 0)
        let point = table.convert(
            NSPoint(x: bounds.midX, y: bounds.midY),
            to: nil
        )
        try run.rightClick(
            at: CGPoint(x: point.x, y: run.window.frame.height - point.y)
        )
        try await run.settled("the row's menu to open") {
            OpenMenu.line(command) != nil
        }
    }

    func fixture(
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

    func answer(
        rows: [BridgeImportListItem],
        pending: UInt32,
        skipped: UInt32
    ) -> FakeImportList.Answer {
        .init(
            rows: rows,
            count: .init(
                rows: UInt64(rows.count),
                narrowed: nil,
                tabs: .init(pending: pending, done: 0, skipped: skipped)
            )
        )
    }

    private func broken(_ title: String, separable: Bool = false)
        -> BridgeImportListItem
    {
        PreviewData.invalidItem(
            ImportListFixture.invalidCandidate(title, separable: separable)
        )
    }

    nonisolated static var unexpectedAction: BridgeError {
        .Diagnostic(
            category: .internal,
            detail: "Unexpected import list action."
        )
    }
}
