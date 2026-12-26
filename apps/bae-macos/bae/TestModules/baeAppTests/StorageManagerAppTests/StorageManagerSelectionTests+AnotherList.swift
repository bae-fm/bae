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

/// The selection while the Storage manager's list takes another sort or
/// search text.
extension StorageManagerSelectionTests {
    @Test("A search keeps the inspector on a release it still lists")
    func aSearchKeepsTheInspectorOnAReleaseItStillLists() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the release to be selected") {
                    table.selectedRowIndexes == [1]
                }
                run.app.line.hold(read: "StorageSelectionSubscription")
                let field = try run.editableTextField()
                try #require(HostedInput.focus(field, in: run.window))
                try await run.settled("the filter field to take the keys") {
                    run.isEditingText
                }
                try run.type("2")
                try await run.settled("the list to answer the search") {
                    table.numberOfRows == 1
                }
                try Self.expectInspected("rel-row-2", in: run)
                try #require(
                    run.app.line.handOn(read: "StorageSelectionSubscription")
                )
                try await run.settled()
                try Self.expectInspected("rel-row-2", in: run)
            }
        }
    }

    @Test("Another sort keeps the inspector on its release and file")
    func anotherSortKeepsTheInspectorOnItsReleaseAndFile() async throws {
        let file = StorageInspectorTests.file(1)
        try await StorageManagerFixture.open(
            files: [StorageManagerFixture.cloud.id: [file]]
        ) { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 1, in: table)
                try await run.settled("the inspector to list the file") {
                    try run.nodes()
                        .contains {
                            run.isRow($0, titled: file.originalFilename)
                        }
                }
                let row = try StorageInspectorTests.fileRow(
                    file.originalFilename,
                    in: run
                )
                try run.click(centerOf: row)
                try await run.settled("the file's details to show") {
                    try StorageInspectorTests.detailsHeading(in: run)
                        == file.name
                }
                let selectionReads = run.calls(
                    "transfers.subscribeStorageSelection"
                )
                let inspected = run.calls("storageInspector.setId")

                try HostedInput.click(headingTitled: "Size", in: table)
                try await run.settled("the list to sort by size") {
                    table.selectedRowIndexes == [2]
                }

                #expect(
                    try StorageInspectorTests.detailsHeading(in: run)
                        == file.name
                )
                #expect(
                    run.calls("transfers.subscribeStorageSelection")
                        == selectionReads
                )
                #expect(run.calls("storageInspector.setId") == inspected)
            }
        }
    }

    @Test("Select All that core still reads goes on through another sort")
    func selectAllGoesOnThroughAnotherSort() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                run.app.line.hold(call: "storageIds")
                try run.key(.a, modifiers: .command)
                try await run.settled()
                try HostedInput.click(headingTitled: "Size", in: table)
                try await run.settled("the list to sort by size") {
                    try StorageManagerFixture.shownTitles(in: run) == [
                        "Album 03", "Album 01", "Album 02", "Album 04",
                    ]
                }
                try #require(run.app.line.handOnHeld(call: "storageIds"))
                try await run.settled("each release to be selected") {
                    table.selectedRowIndexes == [0, 1, 2, 3]
                }
            }
        }
    }
}
