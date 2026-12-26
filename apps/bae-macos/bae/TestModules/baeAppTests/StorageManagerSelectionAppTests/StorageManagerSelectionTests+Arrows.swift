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
                try Self.expectInspected("rel-row-2", in: run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Down moves from the picked release once its row has scrolled away")
    func anArrowAfterTheRowScrollsAwayMovesFromIt() async throws {
        try await StorageManagerFixture.open(
            rows: StorageManagerFixture.longList
        ) {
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
                #expect(
                    run.lastSelection()
                        == "[\"rel-row-2\"]"
                )
            }
        }
    }

    @Test("Down after Select All moves from the last selected release")
    func anArrowAfterSelectAllMovesFromTheEndOfTheSelection() async throws {
        try await StorageManagerFixture.open(
            rows: StorageManagerFixture.longList
        ) {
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
                #expect(
                    run.lastSelection()
                        == "[\"rel-row-200\"]"
                )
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
                    run.lastSelection()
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
                    run.lastSelection()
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
                #expect(run.lastSelection() == "[]")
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
                #expect(
                    run.lastSelection()
                        == "[\"rel-row-5\"]"
                )
            }
        }
    }

    /// Core's answer to where an arrow key goes, which a test holds until it
    /// hands it on.
    private static let beside = "storageReleaseBeside"
    /// Core's answer to each Shift arrow press, held the same way.
    private static let extending = "storageExtendBeside"

    /// A release that sorts above the fixture's four.
    private static let rowOnTop = PreviewData.storageRow(
        index: 9,
        title: "Album 00",
        artist: "Artist 09",
        status: .onOneDevice,
        actions: [.upload]
    )

    /// Opens the Storage manager over `rows`, clicks the row `row`, and runs
    /// `body` with the keys going to the table and that release selected.
    private static func picking(
        _ row: Int,
        of rows: [BridgeStorageRow] = StorageManagerFixture.rows,
        _ body: (HarnessWindow, StorageTable) async throws -> Void
    ) async throws {
        try await StorageManagerFixture.open(rows: rows) { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: row, in: table)
                try await run.settled("the release to be selected") {
                    table.selectedRowIndexes == [row]
                }
                try await body(run, table)
            }
        }
    }

    @Test("A held arrow key moves one release for each answer of core")
    func aHeldArrowMovesOneReleaseForEachAnsweredRead() async throws {
        try await Self.picking(0) { run, table in
            run.app.line.hold(call: Self.beside)
            for _ in 0..<3 { try run.key(.downArrow) }
            try await run.settled()

            let over = try await run.overBudget(
                .storageManager(.selectNextRelease),
                settling: "the second release to be selected",
                until: { table.selectedRowIndexes == [1] }
            ) {
                try #require(run.app.line.handOnHeld(call: Self.beside))
            }
            #expect(
                run.lastSelection() == "[\"rel-row-2\"]"
            )
            try #require(run.app.line.handOnHeld(call: Self.beside))
            try await run.settled("the third release to be selected") {
                table.selectedRowIndexes == [2]
            }
            #expect(
                run.lastSelection() == "[\"rel-row-3\"]"
            )
            #expect(run.calls(Self.beside).count == 2)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A held Shift arrow extends one release for each answer of core")
    func aHeldShiftArrowExtendsOneReleaseForEachAnsweredRead() async throws {
        try await Self.picking(0) { run, table in
            run.app.line.hold(call: Self.extending)
            for _ in 0..<3 {
                try run.key(.downArrow, modifiers: .shift)
            }
            try await run.settled()

            let over = try await run.overBudget(
                .storageManager(.extendSelectionByArrow),
                settling: "the range to grow",
                until: { table.selectedRowIndexes == [0, 1] }
            ) {
                try #require(run.app.line.handOnHeld(call: Self.extending))
            }
            try #require(run.app.line.handOnHeld(call: Self.extending))
            try await run.settled("the range to grow again") {
                table.selectedRowIndexes == [0, 1, 2]
            }
            #expect(
                run.lastSelection()
                    == "[\"rel-row-1\", \"rel-row-2\", \"rel-row-3\"]"
            )
            #expect(run.calls(Self.extending).count == 2)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A click on a row drops the arrow press that waits")
    func aPressOfARowDropsTheArrowThatWaits() async throws {
        try await Self.picking(0) { run, table in
            run.app.line.hold(call: Self.beside)
            try run.key(.downArrow)
            try run.key(.downArrow)
            try await run.settled()

            let over = try await run.overBudget(
                .storageManager(.selectAnotherRelease),
                settling: "the clicked release to be selected",
                until: { table.selectedRowIndexes == [2] }
            ) {
                try HostedInput.click(row: 2, in: table)
            }
            #expect(
                !run.app.line.waitingCalls.contains {
                    $0.name == Self.beside
                }
            )
            #expect(table.selectedRowIndexes == [2])
            #expect(
                run.lastSelection() == "[\"rel-row-3\"]"
            )
            #expect(run.calls(Self.beside).count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Down with no selection starts at the release under the header's edge"
    )
    func anArrowWithNoSelectionStartsAtTheFirstReleaseInSight() async throws {
        try await StorageManagerFixture.open(
            rows: StorageManagerFixture.longList
        ) {
            run,
            table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                let scroll = try #require(table.enclosingScrollView)
                // The release at position 40 stands just above what the
                // header leaves uncovered.
                try await scroll.wheel(
                    to: table.rect(ofRow: 40).maxY
                        - scroll.contentView.contentInsets.top
                )
                try await run.settled()

                try run.key(.downArrow)
                try await run.settled("a release to be selected") {
                    !table.selectedRowIndexes.isEmpty
                }
                #expect(table.selectedRowIndexes == [41])
                #expect(
                    run.lastSelection()
                        == "[\"rel-row-42\"]"
                )
            }
        }
    }

    @Test("A scroll drops the arrow press that core is reading")
    func aScrollDropsTheArrowOnItsWay() async throws {
        try await Self.picking(1, of: StorageManagerFixture.longList) {
            run,
            table in
            run.app.line.hold(call: Self.beside)
            try run.key(.downArrow)
            try await run.settled()

            let scroll = try #require(table.enclosingScrollView)
            try await scroll.wheel(to: scroll.contentView.bounds.origin.y + 140)
            let scrolled = table.visibleRect.minY

            #expect(
                !run.app.line.waitingCalls.contains {
                    $0.name == Self.beside
                }
            )
            #expect(
                run.lastSelection() == "[\"rel-row-2\"]"
            )
            #expect(table.visibleRect.minY == scrolled)
        }
    }

    @Test("A Shift arrow selects the range core read with the release it picks")
    func aShiftArrowSelectsTheRangeItsOwnReadAnswered() async throws {
        try await Self.picking(0) { run, table in
            try run.key(.downArrow, modifiers: .shift)
            try await run.settled("the range to grow") {
                table.selectedRowIndexes == [0, 1]
            }
            run.app.line.hold(call: Self.extending)
            try run.key(.downArrow, modifiers: .shift)
            try await run.settled()
            // The release the press picks leaves the list before core answers.
            var rows = StorageManagerFixture.rows
            rows.remove(at: 2)
            run.app.handle.fakeTransfers.storage.list.deliverRows(rows)
            try await run.settled("the release to leave the list") {
                table.numberOfRows == 3
            }

            let over = try await run.overBudget(
                .storageManager(.extendSelectionByArrow),
                settling: "core's answer to be taken",
                until: { true }
            ) {
                try #require(run.app.line.handOnHeld(call: Self.extending))
            }
            #expect(
                run.lastSelection()
                    == "[\"rel-row-1\", \"rel-row-2\", \"rel-row-3\"]"
            )
            #expect(table.selectedRowIndexes == [0, 1])
            #expect(run.calls(Self.extending).count == 2)
            #expect(run.calls(Self.beside).isEmpty)
            #expect(run.calls("storageIdsBetween").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Down after Inspect moves from the inspected release")
    func anArrowAfterInspectMovesFromTheInspectedRelease() async throws {
        try await Self.picking(0) { run, table in
            try HostedInput.click(row: 2, in: table, modifiers: .command)
            try await run.settled("the second release to join the selection") {
                table.selectedRowIndexes == [0, 2]
            }
            try run.rightClick(row: 0, in: table)
            try await run.chooseInMenu("Inspect")
            try await run.settled("the inspected release to be selected") {
                table.selectedRowIndexes == [0]
            }

            let over = try await run.overBudget(
                .storageManager(.selectNextRelease),
                settling: "the next release to be selected",
                until: { table.selectedRowIndexes == [1] }
            ) {
                try run.key(.downArrow)
            }
            #expect(
                run.lastSelection() == "[\"rel-row-2\"]"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The key comes before the table draws the release that arrived above
    /// the picked one.
    @Test("Down moves from the picked release when a release arrives above it")
    func anArrowMovesFromThePickedReleaseWhenARowArrivesAboveIt()
        async throws
    {
        try await Self.picking(1) { run, table in
            // Core answers the key after the table has drawn the arrival,
            // whose work is no part of the key's.
            run.app.line.hold(call: Self.beside)
            run.app.handle.fakeTransfers.storage.list.deliverRows(
                [Self.rowOnTop] + StorageManagerFixture.rows
            )
            try run.key(.downArrow)
            try await run.settled("the release to arrive on top") {
                table.numberOfRows == 5 && table.selectedRowIndexes == [2]
            }

            let over = try await run.overBudget(
                .storageManager(.selectNextRelease),
                settling: "the third release to be selected",
                until: { table.selectedRowIndexes == [3] }
            ) {
                try #require(run.app.line.handOnHeld(call: Self.beside))
            }
            #expect(
                run.lastSelection() == "[\"rel-row-3\"]"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Down picks the first release in view once the picked one is gone")
    func anArrowWithThePickedReleaseGonePicksTheFirstInView() async throws {
        try await Self.picking(1) { run, table in
            var rows = StorageManagerFixture.rows
            rows.remove(at: 1)
            run.app.handle.fakeTransfers.storage.list.deliverRows(rows)
            try await run.settled("the picked release to leave the list") {
                table.numberOfRows == 3 && table.selectedRowIndexes.isEmpty
            }

            let over = try await run.overBudget(
                .storageManager(.selectNextRelease),
                settling: "the first release to be selected",
                until: { table.selectedRowIndexes == [0] }
            ) {
                try run.key(.downArrow)
            }
            #expect(
                run.lastSelection() == "[\"rel-row-1\"]"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Up after Select All picks the first release")
    func anUpArrowAfterSelectAllMovesFromTheStartOfTheSelection() async throws {
        try await Self.picking(2) { run, table in
            try run.key(.a, modifiers: .command)
            try await run.settled("the releases to be selected") {
                table.selectedRowIndexes == [0, 1, 2, 3]
            }

            let over = try await run.overBudget(
                .storageManager(.selectNextRelease),
                settling: "the first release to be selected",
                until: { table.selectedRowIndexes == [0] }
            ) {
                try run.key(.upArrow)
            }
            #expect(
                run.lastSelection() == "[\"rel-row-1\"]"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Another sort drops the arrow press that core is reading")
    func anotherSortDropsTheArrowOnItsWay() async throws {
        try await Self.picking(1) { run, table in
            run.app.line.hold(call: Self.beside)
            try run.key(.downArrow)
            try await run.settled()

            // By size the picked release is third.
            let over = try await run.overBudget(
                .storageManager(.sortBySize),
                settling: "the releases to sort by size",
                until: { table.selectedRowIndexes == [2] }
            ) {
                try HostedInput.click(headingTitled: "Size", in: table)
            }
            #expect(
                !run.app.line.waitingCalls.contains {
                    $0.name == Self.beside
                }
            )
            #expect(table.selectedRowIndexes == [2])
            #expect(
                run.lastSelection() == "[\"rel-row-2\"]"
            )
            // The inspector stays on the release through the sort.
            #expect(run.calls("storageInspector.setId") == ["rel-row-2"])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Select All drops the arrow press that core is reading")
    func selectAllDropsTheArrowOnItsWay() async throws {
        try await Self.picking(1) { run, table in
            run.app.line.hold(call: Self.beside)
            try run.key(.downArrow)
            try await run.settled()

            let over = try await run.overBudget(
                .storageManager(.selectAll),
                settling: "the releases to be selected",
                until: { table.selectedRowIndexes == [0, 1, 2, 3] }
            ) {
                try run.key(.a, modifiers: .command)
            }
            #expect(
                !run.app.line.waitingCalls.contains {
                    $0.name == Self.beside
                }
            )
            #expect(table.selectedRowIndexes == [0, 1, 2, 3])
            #expect(
                run.lastSelection()
                    == "[\"rel-row-1\", \"rel-row-2\", \"rel-row-3\", \"rel-row-4\"]"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
