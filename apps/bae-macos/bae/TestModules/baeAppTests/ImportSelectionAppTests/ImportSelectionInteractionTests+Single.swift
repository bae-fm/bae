import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

extension ImportSelectionInteractionTests {
    @Test("Clicking a skipped row selects it and opens its folder")
    func clicksRow() async throws {
        try await selectSingle(.selectRow, row: 0)
    }

    @Test("The Down arrow replaces the selection with the next row")
    func movesSelectionDown() async throws {
        try await selectSingle(.selectNextRow, row: 1)
    }

    @Test("Command-click adds a row to the selection")
    func commandClicksRow() async throws {
        try await selectSeveral(.commandClickRow, through: 1) { _, table in
            try HostedInput.click(row: 1, in: table, modifiers: .command)
        }
    }

    @Test("Shift-click asks core for the range from the anchor to the click")
    func shiftClicksRow() async throws {
        try await selectSeveral(.shiftClickRow, through: 2) { _, table in
            try HostedInput.click(row: 2, in: table, modifiers: .shift)
        }
    }

    @Test("Shift-Down extends the selection to the next row")
    func shiftArrowsDown() async throws {
        try await selectSeveral(.shiftArrowRow, through: 1) { run, _ in
            try run.key(.downArrow, modifiers: .shift)
        }
    }

    @Test("A broken folder's Skipped link shows the folder under Skipped")
    func followsSkippedLink() async throws {
        let folder = Self.invalidFolders[0]
        let key = folder.candidateKey
        let found = ImportListFixture.item(folder.sourceFolderName)
        let skipped = PreviewData.invalidItem(folder)
        let fixture = FakeImportList.Fixture(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { request in
                .init(
                    rows: request.view.tab == .skipped ? [skipped] : [found],
                    count: .init(
                        rows: 1,
                        narrowed: nil,
                        tabs: .init(pending: 1, done: 0, skipped: 1)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
        let under = ImportListFixture.request(
            tab: .skipped,
            order: .newestFirst
        )
        // The scan found the Found folder broken.
        let prepare = { (fake: FakeImport) in
            Self.prepareSkipped(fake)
            fake.list.revealAnswer.change {
                $0 = { _, _ in .init(request: under, position: 0) }
            }
        }
        try await ImportListFixture.open(
            takesKey: false,
            answers: fixture,
            prepare: prepare
        ) {
            run in
            let table = try ImportListFixture.table(in: run)
            let list = run.handle.fakeImport.list
            let asked = try #require(list.countRequests.all.last)
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the broken folder's pane") {
                try run.lists("Folder skipped")
            }
            let over = try await run.overBudget(
                .importList(.followSkippedLink),
                settling: "the Skipped rows to show",
                until: { list.countRequests.all.last == under }
            ) {
                try run.press("Skipped", as: .button)
            }
            #expect(run.target.uiStore.importCandidateTab == .skipped)
            #expect(
                run.calls("importList.revealCandidate") == [
                    "\(asked), \(key.base64EncodedString())"
                ]
            )
            #expect(table.selectedRowIndexes == [0])
            #expect(try run.lists("Folder skipped"))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func selectSeveral(
        _ interaction: ImportListInteraction,
        through row: Int,
        perform: (HarnessWindow, ImportCandidateTableView) throws -> Void
    ) async throws {
        // Shift-Down goes through the application, which needs the key window.
        try await withSkippedTable(
            takesKey: interaction == .shiftArrowRow
        ) { run, table in
            try await selectFirst(in: run, table: table)
            let list = run.handle.fakeImport.list
            let request = try #require(list.countRequests.all.last)
            let keys = Self.invalidFolders.prefix(row + 1).map(\.candidateKey)
            let over = try await run.overBudget(
                .importList(interaction),
                settling: "the bulk selection to settle",
                until: { table.selectedRowIndexes == IndexSet(0...row) }
            ) {
                try perform(run, table)
            }
            #expect(try run.lists("\(keys.count) selected"))
            #expect(list.selectionWrites.all.last == keys)
            let from = keys[0].base64EncodedString()
            let to = keys[row].base64EncodedString()
            #expect(
                run.calls("importList.keysBetween")
                    == (interaction == .shiftClickRow
                        ? ["\(request), \(from), \(to)"] : [])
            )
            #expect(
                run.calls("importList.extendBeside")
                    == (interaction == .shiftArrowRow
                        ? ["\(request), \([from]), \(from), 0, false"] : [])
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func selectSingle(
        _ interaction: ImportListInteraction,
        row: Int
    ) async throws {
        let folders = Self.invalidFolders
        try await withSkippedTable(takesKey: false) { run, table in
            if interaction == .selectNextRow {
                try await selectFirst(in: run, table: table)
            }
            let writes = run.handle.fakeImport.list.selectionWrites
            let before = writes.all.count
            let over = try await run.overBudget(
                .importList(interaction),
                settling: "the selected row to open",
                until: { table.selectedRowIndexes == [row] }
            ) {
                if interaction == .selectNextRow {
                    try HostedInput.keyDown(.downArrow, in: run.window)
                }
                else {
                    try HostedInput.click(row: row, in: table)
                }
            }
            let folder = folders[row]
            let encodedKey = folder.candidateKey.base64EncodedString()
            #expect(
                Array(writes.all.dropFirst(before)) == [[folder.candidateKey]]
            )
            for part in ["Head", "Images", "Files"] {
                #expect(
                    run.calls("import.subscribeInvalidCandidate\(part)") == [""]
                )
            }
            #expect(run.calls("invalidCandidateHead.setId").last == encodedKey)
            #expect(
                run.calls("invalidCandidateImages.setId").last == encodedKey
            )
            #expect(run.calls("invalidCandidateFiles.setId").last == encodedKey)
            // The pane's own words about the folder, which its row lacks.
            #expect(try run.lists("Folder skipped"))
            #expect(try run.lists(folder.sourceFolderName))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Opens the Skipped tab's table and runs `body`: in a key focus scope,
    /// which the keys sent through the application need, unless `takesKey` is
    /// false, and then in a window that never takes the key focus.
    private func withSkippedTable(
        takesKey: Bool,
        _ body:
            @MainActor (HarnessWindow, ImportCandidateTableView) async throws ->
            Void
    ) async throws {
        try await ImportListFixture.open(
            takesKey: takesKey,
            answers: Self.skippedFixture,
            prepare: Self.prepareSkipped
        ) { run in
            try run.press("Skipped, 3", as: .tab)
            try await run.settled("the skipped rows to arrive") {
                run.handle.fakeImport.list.countRequests.all.last?.view.tab
                    == .skipped
            }
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocusIfWindowTakesKey {
                try #require(HostedInput.focus(table, in: run.window))
                try await body(run, table)
            }
        }
    }

    private func selectFirst(
        in run: HarnessWindow,
        table: ImportCandidateTableView
    ) async throws {
        try HostedInput.keyDown(.downArrow, in: run.window)
        try await run.settled("the first row to be selected") {
            table.selectedRowIndexes == [0]
        }
        try #require(try run.lists(Self.invalidFolders[0].sourceFolderName))
    }

    private static let invalidFolders: [BridgeInvalidCandidate] =
        (1...3)
        .map { index in
            ImportListFixture.invalidCandidate(
                "Folder 0\(index)",
                tags: .init(albumTitle: "Release 0\(index)", artist: nil)
            )
        }

    private static let skippedFixture = ImportListFixture.skipped(
        invalidFolders
    )

    private static func prepareSkipped(_ fake: FakeImport) {
        let keys = invalidFolders.map(\.candidateKey)
        fake.invalidCandidates.change {
            $0 = Dictionary(
                uniqueKeysWithValues: invalidFolders.map {
                    ($0.candidateKey, $0)
                }
            )
        }
        fake.list.selectionSummary.change {
            $0 = { keys in
                .init(
                    count: UInt64(keys.count),
                    single: keys.count == 1
                        ? .invalidCandidate(key: keys[0]) : nil,
                    offers: []
                )
            }
        }
        // The release after the one the key moves from, or the first.
        fake.list.releaseBesideAnswer.change {
            $0 = { _, from, _, _ in
                let next =
                    from.first.flatMap { keys.firstIndex(of: $0) }
                    .map { $0 + 1 } ?? 0
                return .init(candidateKey: keys[next], position: UInt64(next))
            }
        }
        // Shift with the arrow reaches the release after the one picked
        // last, from the first release.
        fake.list.extendBesideAnswer.change {
            $0 = { request, from, anchor, _, _ in
                guard request.view.tab == .skipped, anchor == keys[0],
                    let held = from.first.flatMap({ keys.firstIndex(of: $0) })
                else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "Unexpected Shift arrow on Skipped."
                    )
                }
                let next = held + 1
                return .init(
                    release: .init(
                        candidateKey: keys[next],
                        position: UInt64(next)
                    ),
                    range: Array(keys[...next]),
                    left: nil
                )
            }
        }
        fake.list.rangeKeys.change {
            $0 = { request, from, to in
                guard request.view.tab == .skipped, from == keys[0],
                    let end = keys.firstIndex(of: to)
                else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "Unexpected selection range on Skipped."
                    )
                }
                return Array(keys[...end])
            }
        }
    }
}
