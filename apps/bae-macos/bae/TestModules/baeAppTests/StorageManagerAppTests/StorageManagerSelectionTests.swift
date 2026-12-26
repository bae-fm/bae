import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person picks releases in the Storage manager's list. Spec §4.2: the
/// inspector shows the one release the selection holds, and says *Select a
/// release* for none or several.
@MainActor
@Suite("Selecting in the Storage manager", .serialized)
struct StorageManagerSelectionTests {
    @Test("Clicking a release selects it and shows its files in the inspector")
    func clicksRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                let over = try await run.overBudget(
                    .storageManager(.selectRelease),
                    settling: "the inspector to show the release's files",
                    until: { table.selectedRowIndexes == [1] }
                ) {
                    try HostedInput.click(row: 1, in: table)
                }
                try Self.expectInspected("rel-row-2", in: run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A typed letter leaves the selection as it was")
    func typingALetterKeepsTheSelection() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                let writes = run.calls("storageSelection.setSelected")
                let over = try await run.overBudget(
                    .storageManager(.typeInList),
                    settling: "the typed letter to leave the list as it was",
                    until: { table.selectedRowIndexes == [1] }
                ) {
                    try HostedInput.type("x", in: run.window)
                }
                #expect(run.calls("storageSelection.setSelected") == writes)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Command-click adds a release and the inspector asks for one")
    func commandClicksRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                let over = try await run.overBudget(
                    .storageManager(.commandClickRelease),
                    settling: "the second release to join the selection",
                    until: { table.selectedRowIndexes == [1, 2] }
                ) {
                    try HostedInput.click(
                        row: 2,
                        in: table,
                        modifiers: .command
                    )
                }
                #expect(
                    run.calls("storageSelection.setSelected").last
                        == "[\"rel-row-2\", \"rel-row-3\"]"
                )
                #expect(try run.lists("Select a release"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// More releases than the table shows at once, in the list's order.
    static let longList = (1...200)
        .map { index in
            PreviewData.storageRow(
                index: index,
                title: String(format: "Album %03d", index),
                artist: "Artist",
                status: .onOneDevice,
                actions: [.upload]
            )
        }

    /// The releases the list's selection read was last asked about.
    static func lastSelection(_ run: HarnessWindow) -> String? {
        run.calls("storageSelection.setSelected").last
    }

    /// Expects the screen to have told core that the release `id` names is
    /// selected alone, and the inspector to list its file.
    static func expectInspected(_ id: String, in run: HarnessWindow) throws {
        #expect(lastSelection(run) == "[\"\(id)\"]")
        #expect(run.calls("storageInspector.setId").last == id)
        let file = StorageManagerFixture.audioName(of: id)
        #expect(try run.nodes().contains { run.isRow($0, titled: file) })
    }

    /// Expects the whole of `row` in view, below the table's header.
    static func expectShown(row: Int, of table: StorageTable) {
        let rect = table.rect(ofRow: row)
        #expect(table.visibleRect.minY <= rect.minY)
        #expect(rect.maxY <= table.visibleRect.maxY)
    }
}
