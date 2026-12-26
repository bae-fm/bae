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
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The release picked last in the Storage manager's list, which the arrow
/// keys and Shift gestures move from.
extension StorageManagerSelectionTests {
    @Test("Command-click picks the release that it adds or takes out")
    func aReleaseAddedOrTakenOutIsTheReleasePickedLast() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                try HostedInput.click(row: 2, in: table, modifiers: .command)
                try await run.settled("the third release to join") {
                    table.selectedRowIndexes == [0, 2]
                }
                try run.key(.downArrow)
                try await run.settled("Down to move from the added release") {
                    table.selectedRowIndexes == [3]
                }

                try HostedInput.click(row: 0, in: table, modifiers: .command)
                try await run.settled("the first release to join") {
                    table.selectedRowIndexes == [0, 3]
                }
                let over = try await run.overBudget(
                    .storageManager(.takeOutRelease),
                    settling: "the last release to leave the selection",
                    until: { table.selectedRowIndexes == [0] }
                ) {
                    try HostedInput.click(
                        row: 3,
                        in: table,
                        modifiers: .command
                    )
                }
                try Self.expectInspected("rel-row-1", in: run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try run.key(.upArrow)
                try await run.settled("Up to move from the release taken out") {
                    table.selectedRowIndexes == [2]
                }

                try HostedInput.click(row: 0, in: table, modifiers: .command)
                try await run.settled("the first release to join again") {
                    table.selectedRowIndexes == [0, 2]
                }
                try HostedInput.click(row: 2, in: table, modifiers: .command)
                try await run.settled("the third release to leave") {
                    table.selectedRowIndexes == [0]
                }
                try HostedInput.click(row: 3, in: table, modifiers: .shift)
                try await run.settled("the range from it to be selected") {
                    table.selectedRowIndexes.isSuperset(of: [2, 3])
                }
                #expect(
                    run.calls("storageIdsBetween").last?
                        .hasSuffix("rel-row-3, rel-row-4") == true
                )
            }
        }
    }

    @Test("A selection of several releases, or of none, picks none")
    func aSelectionOfSeveralOrNoneLeavesNonePicked() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                try run.key(.a, modifiers: .command)
                try await run.settled("the releases to be selected") {
                    table.selectedRowIndexes == [0, 1, 2, 3]
                }
                // With none picked, Down moves from the end of the selection.
                try run.key(.downArrow)
                try await run.settled("the last release to be selected") {
                    table.selectedRowIndexes == [3]
                }

                let below = table.rect(ofRow: 3)
                let point = NSPoint(x: below.midX, y: below.maxY + below.height)
                try #require(table.visibleRect.contains(point))
                let over = try await run.overBudget(
                    .storageManager(.deselectReleases),
                    settling: "the selection to clear",
                    until: { table.selectedRowIndexes.isEmpty }
                ) {
                    try HostedInput.track(
                        table,
                        at: table.convert(point, to: nil)
                    )
                }
                #expect(run.lastSelection() == "[]")
                #expect(try run.lists("Select a release"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                // With none picked or selected, Down takes the first in view.
                try run.key(.downArrow)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
            }
        }
    }

    @Test("Another sort or search text keeps the picked release")
    func anotherSortOrSearchKeepsThePickedRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                try HostedInput.click(row: 2, in: table, modifiers: .command)
                try await run.settled("the third release to join") {
                    table.selectedRowIndexes == [0, 2]
                }
                // By size: the third release, the first, the second, the
                // fourth.
                let over = try await run.overBudget(
                    .storageManager(.sortBySize),
                    settling: "the list to sort by size",
                    until: { table.selectedRowIndexes == [0, 1] }
                ) {
                    try HostedInput.click(headingTitled: "Size", in: table)
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try #require(HostedInput.focus(table, in: run.window))
                try run.key(.downArrow)
                try await run.settled("Down to move from the picked release") {
                    table.selectedRowIndexes == [1]
                }

                try HostedInput.click(row: 3, in: table, modifiers: .command)
                try await run.settled("the fourth release to join") {
                    table.selectedRowIndexes == [1, 3]
                }
                try HostedInput.click(row: 0, in: table, modifiers: .command)
                try await run.settled("the third release to join") {
                    table.selectedRowIndexes == [0, 1, 3]
                }
                let field = try run.editableTextField()
                try #require(HostedInput.focus(field, in: run.window))
                try await run.settled("the filter field to take the keys") {
                    run.isEditingText
                }
                // Every release's title holds the text.
                try run.type("0")
                try await run.settled("the list to answer the search") {
                    table.numberOfRows == 4
                        && table.selectedRowIndexes == [0, 1, 3]
                }
                try #require(HostedInput.focus(table, in: run.window))
                try run.key(.downArrow)
                try await run.settled("Down to move from the picked release") {
                    table.selectedRowIndexes == [1]
                }
            }
        }
    }

    @Test("Select All keeps the picked release until core answers")
    func selectAllLeavesNonePickedOnceCoreAnswers() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                // Before core answers, Down moves from the picked release, and
                // its selection replaces Select All's.
                run.app.line.hold(call: "storageIds")
                try run.key(.a, modifiers: .command)
                try await run.settled()
                #expect(table.selectedRowIndexes == [0])
                try run.key(.downArrow)
                try await run.settled("the second release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                #expect(
                    !run.app.line.waitingCalls.contains {
                        $0.name == "storageIds"
                    }
                )

                let over = try await run.overBudget(
                    .storageManager(.selectAll),
                    settling: "the releases to be selected",
                    until: { table.selectedRowIndexes == [0, 1, 2, 3] }
                ) {
                    try run.key(.a, modifiers: .command)
                    try await run.settled()
                    try #require(
                        run.app.line.handOnHeld(call: "storageIds")
                    )
                }
                #expect(
                    run.lastSelection()
                        == "[\"rel-row-1\", \"rel-row-2\", \"rel-row-3\", \"rel-row-4\"]"
                )
                #expect(try run.lists("Select a release"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                // With none picked, Down moves from the end of the selection.
                try run.key(.downArrow)
                try await run.settled("the last release to be selected") {
                    table.selectedRowIndexes == [3]
                }
            }
        }
    }
}
