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
@testable import baeImportTestSupport
@testable import baeWorkBudgets

/// The bulk pane's actions on both of the Found tab's rows.
extension ImportListActionTests {
    @Test("Skip selected moves the Found selection to Skipped")
    func skipsSelection() async throws {
        try await runs(
            SelectionAction(
                action: .skip,
                control: "Skip selected 2",
                interaction: .skipSelection,
                after: Self.answer(rows: [], pending: 0, skipped: 2),
                offered: .restore
            )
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
        try await runs(
            SelectionAction(
                action: .identify,
                control: "Identify selected 2",
                interaction: .identifySelection,
                after: bothRowsFound(),
                offered: .cancelIdentification
            )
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
        try await runs(
            SelectionAction(
                action: .import,
                control: "Import 2",
                interaction: .importSelection,
                after: bothRowsFound(),
                offered: .cancelImport
            )
        ) { run throws in
            #expect(
                try run.element(
                    named: "Cancel import of selected 2",
                    as: .button
                ) != nil
            )
        }
    }

    /// One action of the bulk pane on the Found selection: `control` runs
    /// `action`, which `interaction` budgets, and core then answers the list
    /// `after` and a selection that offers `offered`.
    struct SelectionAction {
        let action: BridgeCandidateAction
        let control: String
        let interaction: ImportListInteraction
        let after: FakeImportList.Answer
        let offered: BridgeCandidateAction
    }

    private static let titles = ["Release 01", "Release 02"]

    /// The Found tab with both rows.
    private func bothRowsFound() -> FakeImportList.Answer {
        Self.answer(
            rows: Self.titles.map { ImportListFixture.item($0) },
            pending: 2,
            skipped: 0
        )
    }

    /// Selects both of the Found tab's rows, presses the control of
    /// `selected`, and `check` reads what the window shows then.
    private func runs(
        _ selected: SelectionAction,
        check: (HarnessWindow) throws -> Void
    ) async throws {
        let keys = Self.titles.map { ImportListFixture.key(for: $0) }
        let current = Recorded(bothRowsFound())
        let acted = Recorded(false)
        let fixture = Self.fixture(for: .pending, current: current)
        let prepare = { (fake: FakeImport) in
            Self.prepare(
                fake.list,
                for: selected,
                keys: keys,
                current: current,
                acted: acted
            )
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            try await selectBothRows(in: run)
            let button = try run.control(selected.control)
            let request = try #require(
                run.handle.fakeImport.list.countRequests.all.last
            )
            let over = try await run.overBudget(
                .importList(selected.interaction),
                settling: "\(selected.control) to run on both rows",
                until: { acted.value }
            ) {
                try HostedInput.click(button, in: run.window)
            }
            try check(run)
            let encoded = keys.map { $0.base64EncodedString() }
            #expect(run.calls("importList.selectionActionProgress") == [""])
            #expect(
                run.calls("importList.runSelectionAction")
                    == ["\(request), \(selected.action), \(encoded)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Core's answers to the selection's action: the selection offers the
    /// action, and once it runs on `keys` the list answers `selected.after`.
    private static func prepare(
        _ list: FakeImportList,
        for selected: SelectionAction,
        keys: [Data],
        current: Recorded<FakeImportList.Answer>,
        acted: Recorded<Bool>
    ) {
        let before = selection(offering: selected.action)
        let after = selection(offering: selected.offered)
        list.allKeys.change { $0 = { _ in keys } }
        list.selectionSummary.change {
            $0 = { _ in acted.value ? after : before }
        }
        list.selectionAction.change {
            $0 = { [weak list] request, action, chosen in
                guard let list, request.view.tab == .pending,
                    action == selected.action, chosen == keys
                else {
                    throw unexpectedAction
                }
                current.change { $0 = selected.after }
                acted.change { $0 = true }
                list.publish(selected.after, for: request)
                list.publishSelection(after)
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
                .fixture(action, count: 2, enabled: true),
                .fixture(.revealFolder, count: 2, enabled: true),
            ]
        )
    }
}
