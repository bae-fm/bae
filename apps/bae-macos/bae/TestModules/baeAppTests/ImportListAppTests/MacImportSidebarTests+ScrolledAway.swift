import BaeKit
import FakeCore
import Foundation
import Testing

@testable import ImportWindow
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

extension MacImportSidebarTests {
    /// The table drops the view of a row scrolled far away, and a release
    /// arrives above that row, which the table has not drawn yet.
    @Test("A Shift-click from a release scrolled away starts its range there")
    func aShiftPressFromAReleaseScrolledAwayStartsItsRangeThere()
        async throws
    {
        let releases = (1...60)
            .map { ImportListFixture.item("Release \($0)") }
        try await Self.openSecondTable(rows: releases) { second in
            try HostedInput.click(row: 0, in: second.table)
            try await second.run.settled("the first release to be selected") {
                second.table.selectedRowIndexes == [0]
            }
            second.table.scrollRowToVisible(40)
            try await second.run.settled("the first row's view to go") {
                second.table.view(
                    atColumn: 0,
                    row: 0,
                    makeIfNecessary: false
                ) == nil
            }
            try await second.moveTheRowsDown()
            let screen = try ImportListFixture.table(in: second.run)
            let over = try await second.run.overBudget(
                .importList(.shiftClickFromRowScrolledAway)
            ) {
                try HostedInput.click(
                    row: 40,
                    in: second.table,
                    modifiers: .shift
                )
            }

            // The arriving release is above the range on the screen.
            #expect(screen.selectedRowIndexes == IndexSet(1...41))
            let request = try second.run.importRequest()
            let from = ImportListFixture.key(for: "Release 1")
                .base64EncodedString()
            let to = ImportListFixture.key(for: "Release 41")
                .base64EncodedString()
            #expect(
                second.run.calls("importList.keysBetween")
                    == ["\(request), \(from), \(to)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
