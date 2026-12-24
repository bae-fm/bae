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

/// The arrow keys and Shift in the Storage manager's list.
extension StorageManagerSelectionTests {
    @Test("An arrow key moves the selection to the next release")
    func movesSelectionDown() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                let over = try await run.overBudget(
                    .storageManager(.selectNextRelease),
                    settling: "the inspector to show the next release's files",
                    until: { table.selectedRowIndexes == [1] }
                ) {
                    try run.key(.downArrow)
                }
                #expect(Self.lastSelection(run) == "[\"rel-row-2\"]")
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

    @Test("Down moves from the picked release once its row has scrolled away")
    func anArrowAfterTheRowScrollsAwayMovesFromIt() async throws {
        try await StorageManagerFixture.open(rows: Self.longList) {
            run,
            table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                table.scrollRowToVisible(150)
                try await run.settled("the first row to leave the view") {
                    table.selectedRowIndexes.isEmpty
                }

                try run.key(.downArrow)
                try await run.settled("the second release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                Self.expectShown(row: 1, of: table)
                #expect(Self.lastSelection(run) == "[\"rel-row-2\"]")
            }
        }
    }

    @Test("Down after Select All moves from the last selected release")
    func anArrowAfterSelectAllMovesFromTheEndOfTheSelection() async throws {
        try await StorageManagerFixture.open(rows: Self.longList) {
            run,
            table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try run.key(.a, modifiers: .command)
                try await run.settled("the releases to be selected") {
                    table.selectedRowIndexes.contains(0)
                }

                try run.key(.downArrow)
                try await run.settled("the last release to be selected") {
                    table.selectedRowIndexes == [199]
                }
                Self.expectShown(row: 199, of: table)
                #expect(Self.lastSelection(run) == "[\"rel-row-200\"]")
            }
        }
    }

    @Test("Shift with an arrow key extends the selection, and back shrinks it")
    func aShiftArrowBackTakesOutTheReleaseItLeaves() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                let over = try await run.overBudget(
                    .storageManager(.extendSelectionByArrow),
                    settling: "the range to grow",
                    until: { table.selectedRowIndexes == [0, 1] }
                ) {
                    try run.key(.downArrow, modifiers: .shift)
                }
                #expect(run.calls("storageExtendBeside").count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                try run.key(.downArrow, modifiers: .shift)
                try await run.settled("the range to grow again") {
                    table.selectedRowIndexes == [0, 1, 2]
                }

                try run.key(.upArrow, modifiers: .shift)
                try await run.settled("the range to shrink") {
                    table.selectedRowIndexes == [0, 1]
                }
                #expect(
                    Self.lastSelection(run)
                        == "[\"rel-row-1\", \"rel-row-2\"]"
                )
            }
        }
    }

    @Test("Shift-click selects the releases up to the clicked one")
    func aShiftClickSelectsTheRange() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                let over = try await run.overBudget(
                    .storageManager(.shiftClickRelease),
                    settling: "the releases to be selected",
                    until: { table.selectedRowIndexes == [0, 1, 2] }
                ) {
                    try HostedInput.click(
                        row: 2,
                        in: table,
                        modifiers: .shift
                    )
                }
                #expect(run.calls("storageIdsBetween").count == 1)
                #expect(
                    Self.lastSelection(run)
                        == "[\"rel-row-1\", \"rel-row-2\", \"rel-row-3\"]"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("An arrow key answered after another filter selects nothing")
    func anArrowAnsweredAfterAnotherFilterSelectsNothing() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the cloud release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                run.app.line.hold(call: "storageReleaseBeside")
                try run.key(.downArrow)
                try await run.settled()

                // Core answers the key once the filter has cleared the
                // selection, and before the new list's first rows arrive.
                try run.press("Cloud", as: .tab)
                try await Wait.untilIdle(
                    before: ContinuousClock.now.advanced(by: .seconds(5)),
                    file: #filePath,
                    line: #line
                ) {
                    table.selectedRowIndexes.isEmpty
                }
                try #require(
                    run.app.line.handOnHeld(call: "storageReleaseBeside")
                )
                try await run.settled("the list to show the cloud's releases") {
                    table.numberOfRows == 2
                }
                #expect(table.selectedRowIndexes.isEmpty)
                #expect(Self.lastSelection(run) == "[]")
            }
        }
    }

    @Test("Shift-click after another filter selects the clicked release alone")
    func aShiftClickAfterAnotherFilterStartsAtItsOwnRelease() async throws {
        let rows =
            StorageManagerFixture.rows + [StorageManagerFixture.secondPinned]
        try await StorageManagerFixture.open(rows: rows) { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the cloud release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                try run.press("Cloud", as: .tab)
                try await run.settled("the list to keep the cloud's releases") {
                    table.numberOfRows == 3
                        && table.selectedRowIndexes.isEmpty
                }

                try HostedInput.click(row: 2, in: table, modifiers: .shift)
                try await run.settled("the release to be selected") {
                    table.selectedRowIndexes.contains(2)
                }
                #expect(table.selectedRowIndexes == [2])
                #expect(Self.lastSelection(run) == "[\"rel-row-5\"]")
            }
        }
    }
}
