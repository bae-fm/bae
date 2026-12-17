import AppKit
import ApplicationServices
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Commands on import list rows")
struct ImportListActionTests {
    @Test("Skip selected moves the Found selection to Skipped")
    func skipsSelection() async throws {
        let titles = ["Release 01", "Release 02"]
        let keys = titles.map { ImportListFixture.key(for: $0) }
        let pending = answer(
            rows: titles.map { ImportListFixture.item($0) },
            pending: 2,
            skipped: 0
        )
        let skipped = answer(rows: [], pending: 0, skipped: 2)
        let current = Recorded(pending)
        let fixture = fixture(for: .pending, current: current)
        let prepare = { (fake: FakeImport) in
            Self.prepareSkip(
                fake.list,
                keys: keys,
                current: current,
                skipped: skipped
            )
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            try await selectBothRows(in: run)
            let button = try run.importAccessibilityButton("Skip selected 2")
            let request = try #require(
                run.handle.fakeImport.list.countRequests.all.last
            )
            let over = try await run.overBudget(
                .importList(.skipSelection),
                settling: "Skip selected to move both rows",
                until: { current.value.count.rows == 0 }
            ) {
                try #require(
                    AXUIElementPerformAction(button, kAXPressAction as CFString)
                        == .success
                )
            }
            #expect(try run.lists("Nothing here yet"))
            #expect(try run.element(named: "Found, 0", as: .tab) != nil)
            #expect(try run.element(named: "Skipped, 2", as: .tab) != nil)
            #expect(
                try run.element(named: "Restore to pending 2", as: .button)
                    != nil
            )
            let encoded = keys.map { $0.base64EncodedString() }
            #expect(run.calls("importList.selectionActionProgress") == [""])
            #expect(
                run.calls("importList.runSelectionAction")
                    == ["\(request), skip, \(encoded)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private static func prepareSkip(
        _ list: FakeImportList,
        keys: [Data],
        current: Recorded<FakeImportList.Answer>,
        skipped: FakeImportList.Answer
    ) {
        let beforeSkip = selection(offering: .skip)
        let afterSkip = selection(offering: .restore)
        list.allKeys.change { $0 = { _ in keys } }
        list.selectionSummary.change {
            $0 = { _ in
                current.value.count.tabs.skipped == 0 ? beforeSkip : afterSkip
            }
        }
        list.selectionAction.change {
            $0 = { [weak list] request, action, selected in
                guard let list, request.view.tab == .pending,
                    action == .skip, selected == keys
                else {
                    throw Self.unexpectedAction
                }
                current.change { $0 = skipped }
                list.publish(skipped, for: request)
                list.publishSelection(afterSkip)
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
            try await openFirstRowMenu(containing: command, in: run)
            let over = try await run.overBudget(
                .importList(.separateRow),
                settling: "the separate rows to arrive",
                until: { OpenMenu.lines() == nil }
            ) {
                try OpenMenu.press(command)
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

    private func selectBothRows(in run: GridWindow) async throws {
        let table = try ImportSelectionInteractionTests.table(in: run)
        try #require(HostedInput.focus(table, in: run.window))
        try run.key(.a, modifiers: .command)
        try await run.settled("the two rows to be selected") {
            table.selectedRowIndexes == [0, 1]
        }
    }

    private func openFirstRowMenu(
        containing command: String,
        in run: GridWindow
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
        let key = ImportListFixture.key(for: title)
        return .invalid(
            stableKey: title,
            invalidCandidate: .init(
                candidateKey: key,
                folderPath: key,
                sourceFolderName: title,
                watchedFolderPath: Data("/imports".utf8),
                separable: separable,
                reason: .noValidAudio,
                tags: nil,
                cover: nil
            )
        )
    }

    private nonisolated static var unexpectedAction: BridgeError {
        .Diagnostic(
            category: .internal,
            detail: "Unexpected import list action."
        )
    }
}
