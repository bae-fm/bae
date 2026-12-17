import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ImportWindow
@testable import baeAppTestSupport
@testable import baeGridTestSupport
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
            try Self.press(row: 1, in: table, modifiers: .command)
        }
    }

    @Test("Shift-click asks core for the range from the anchor to the click")
    func shiftClicksRow() async throws {
        try await selectSeveral(.shiftClickRow, through: 2) { _, table in
            try Self.press(row: 2, in: table, modifiers: .shift)
        }
    }

    @Test("Shift-Down extends the selection to the next row")
    func shiftArrowsDown() async throws {
        try await selectSeveral(.shiftArrowRow, through: 1) { run, _ in
            try run.key(.downArrow, modifiers: .shift)
        }
    }

    private func selectSeveral(
        _ interaction: ImportListInteraction,
        through row: Int,
        perform: (GridWindow, ImportCandidateTableView) throws -> Void
    ) async throws {
        try await withSkippedTable { run, table in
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
            let range = run.calls("importList.keysBetween")
            if interaction == .commandClickRow {
                #expect(range.isEmpty)
            }
            else {
                let from = try #require(keys.first).base64EncodedString()
                let to = try #require(keys.last).base64EncodedString()
                #expect(range == ["\(request), \(from), \(to)"])
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func selectSingle(
        _ interaction: ImportListInteraction,
        row: Int
    ) async throws {
        let folders = Self.invalidFolders
        try await withSkippedTable { run, table in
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
                    try run.key(.downArrow)
                }
                else {
                    try Self.press(row: row, in: table)
                }
            }
            let folder = folders[row]
            let encodedKey = folder.candidateKey.base64EncodedString()
            #expect(
                Array(writes.all.dropFirst(before)) == [[folder.candidateKey]]
            )
            #expect(run.calls("invalidCandidateHead.setId").last == encodedKey)
            #expect(
                run.calls("invalidCandidateImages.setId").last == encodedKey
            )
            #expect(run.calls("invalidCandidateFiles.setId").last == encodedKey)
            #expect(try run.lists(folder.sourceFolderName))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func withSkippedTable(
        _ body:
            @MainActor (GridWindow, ImportCandidateTableView) async throws ->
            Void
    ) async throws {
        try await ImportListFixture.open(
            answers: Self.skippedFixture,
            prepare: Self.prepareSkipped
        ) { run in
            try run.press("Skipped, 3", as: .tab)
            try await run.settled("the skipped rows to arrive") {
                run.handle.fakeImport.list.countRequests.all.last?.view.tab
                    == .skipped
            }
            let table = try Self.table(in: run)
            try #require(HostedInput.focus(table, in: run.window))
            try await body(run, table)
        }
    }

    private func selectFirst(
        in run: GridWindow,
        table: ImportCandidateTableView
    ) async throws {
        try run.key(.downArrow)
        try await run.settled("the first row to be selected") {
            table.selectedRowIndexes == [0]
        }
        try #require(try run.lists(Self.invalidFolders[0].sourceFolderName))
    }

    private static func press(
        row: Int,
        in table: ImportCandidateTableView,
        modifiers: NSEvent.ModifierFlags = []
    ) throws {
        let rect = table.rect(ofRow: row)
        try HostedInput.track(
            table,
            at: table.convert(NSPoint(x: rect.midX, y: rect.midY), to: nil),
            modifiers: modifiers
        )
    }

    private static let invalidFolders: [BridgeInvalidCandidate] =
        (1...3)
        .map { index in
            let name = "Folder 0\(index)"
            let key = ImportListFixture.key(for: name)
            return .init(
                candidateKey: key,
                folderPath: key,
                sourceFolderName: name,
                watchedFolderPath: Data("/imports".utf8),
                separable: false,
                reason: .noValidAudio,
                tags: .init(albumTitle: "Release 0\(index)", artist: nil),
                cover: nil
            )
        }

    private static let skippedFixture: FakeImportList.Fixture = {
        let rows = invalidFolders.map {
            BridgeImportListItem.invalid(
                stableKey: $0.sourceFolderName,
                invalidCandidate: $0
            )
        }
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { request in
                let shown = request.view.tab == .skipped ? rows : []
                return .init(
                    rows: shown,
                    count: .init(
                        rows: UInt64(shown.count),
                        narrowed: nil,
                        tabs: .init(pending: 0, done: 0, skipped: 3)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }()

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
