import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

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
                #expect(
                    run.calls("storageSelection.setSelected").last
                        == "[\"rel-row-2\"]"
                )
                #expect(
                    run.calls("storageInspector.setId").last == "rel-row-2"
                )
                let file = StorageManagerFixture.audioName(of: "rel-row-2")
                #expect(
                    try run.nodes().contains { run.isRow($0, titled: file) }
                )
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
}
