import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Commands on import list rows")
struct ImportListActionTests {
    @Test("Skip selected moves the Found selection to Skipped")
    func skipsSelection() async throws {
        try await runsSelectionAction(
            .skip,
            control: "Skip selected 2",
            interaction: .skipSelection,
            after: answer(rows: [], pending: 0, skipped: 2),
            offering: .restore
        ) { run throws in
            #expect(try run.lists("Nothing here yet"))
            #expect(try run.element(named: "Found, 0", as: .tab) != nil)
            #expect(try run.element(named: "Skipped, 2", as: .tab) != nil)
            #expect(
                try run.element(named: "Restore to pending 2", as: .button)
                    != nil
            )
        }
    }

    @Test("Identify selected looks the Found selection up")
    func identifiesSelection() async throws {
        try await runsSelectionAction(
            .identify,
            control: "Identify selected 2",
            interaction: .identifySelection,
            after: answer(
                rows: Self.titles.map { ImportListFixture.item($0) },
                pending: 2,
                skipped: 0
            ),
            offering: .cancelIdentification
        ) { run throws in
            #expect(
                try run.element(
                    named: "Stop identifying selected 2",
                    as: .button
                ) != nil
            )
        }
    }

    @Test("Import on the Found selection imports it")
    func importsSelection() async throws {
        try await runsSelectionAction(
            .import,
            control: "Import 2",
            interaction: .importSelection,
            after: answer(
                rows: Self.titles.map { ImportListFixture.item($0) },
                pending: 2,
                skipped: 0
            ),
            offering: .cancelImport
        ) { run throws in
            #expect(
                try run.element(
                    named: "Cancel import of selected 2",
                    as: .button
                ) != nil
            )
        }
    }

    private static let titles = ["Release 01", "Release 02"]

    /// Selects both of the Found tab's rows and presses `control`, which runs
    /// `action` on them; core then answers the list `after` and a selection
    /// that offers `offered`, and `check` reads what the window shows.
    private func runsSelectionAction(
        _ action: BridgeCandidateAction,
        control: String,
        interaction: ImportListInteraction,
        after: FakeImportList.Answer,
        offering offered: BridgeCandidateAction,
        check: (HarnessWindow) throws -> Void
    ) async throws {
        let keys = Self.titles.map { ImportListFixture.key(for: $0) }
        let current = Recorded(
            answer(
                rows: Self.titles.map { ImportListFixture.item($0) },
                pending: 2,
                skipped: 0
            )
        )
        let acted = Recorded(false)
        let fixture = fixture(for: .pending, current: current)
        let prepare = { (fake: FakeImport) in
            Self.prepare(
                fake.list,
                action: action,
                keys: keys,
                before: Self.selection(offering: action),
                after: (after, Self.selection(offering: offered)),
                current: current,
                acted: acted
            )
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            try await selectBothRows(in: run)
            let button = try run.control(control)
            let request = try #require(
                run.handle.fakeImport.list.countRequests.all.last
            )
            let over = try await run.overBudget(
                .importList(interaction),
                settling: "\(control) to run on both rows",
                until: { acted.value }
            ) {
                try HostedInput.click(button, in: run.window)
            }
            try check(run)
            let encoded = keys.map { $0.base64EncodedString() }
            #expect(run.calls("importList.selectionActionProgress") == [""])
            #expect(
                run.calls("importList.runSelectionAction")
                    == ["\(request), \(action), \(encoded)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Core's answers to the selection's action: `before` offers the action,
    /// and once `expected` runs on `keys` the list answers `after`.
    private static func prepare(
        _ list: FakeImportList,
        action expected: BridgeCandidateAction,
        keys: [Data],
        before: BridgeSelectionSummary,
        after: (FakeImportList.Answer, BridgeSelectionSummary),
        current: Recorded<FakeImportList.Answer>,
        acted: Recorded<Bool>
    ) {
        list.allKeys.change { $0 = { _ in keys } }
        list.selectionSummary.change {
            $0 = { _ in acted.value ? after.1 : before }
        }
        list.selectionAction.change {
            $0 = { [weak list] request, action, selected in
                guard let list, request.view.tab == .pending,
                    action == expected, selected == keys
                else {
                    throw Self.unexpectedAction
                }
                current.change { $0 = after.0 }
                acted.change { $0 = true }
                list.publish(after.0, for: request)
                list.publishSelection(after.1)
                return []
            }
        }
    }

    private static func selection(offering action: BridgeCandidateAction)
        -> BridgeSelectionSummary
    {
        .init(
            count: 2,
            single: nil,
            offers: [
                .init(action: action, count: 2, enabled: true),
                .init(action: .revealFolder, count: 2, enabled: true),
            ]
        )
    }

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

    private func selectBothRows(in run: HarnessWindow) async throws {
        let table = try ImportSelectionInteractionTests.table(in: run)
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

    private func fixture(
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

    private func answer(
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

    private nonisolated static var unexpectedAction: BridgeError {
        .Diagnostic(
            category: .internal,
            detail: "Unexpected import list action."
        )
    }
}
