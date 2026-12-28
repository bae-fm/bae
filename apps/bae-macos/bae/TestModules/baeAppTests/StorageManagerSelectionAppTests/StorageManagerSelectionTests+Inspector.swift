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

/// What the inspector shows as the selection moves to another release, or
/// leaves one.
extension StorageManagerSelectionTests {
    @Test("The inspector keeps a release until core answers for the next")
    func anotherClickTakesTheInspectorToTheNextRelease() async throws {
        try await StorageManagerFixture.open(takesKey: false) { run, table in
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the inspector to list the first file") {
                try Self.listsFile(of: "rel-row-1", in: run)
            }
            run.app.line.hold(read: "StorageInspectorSubscription")
            try HostedInput.click(row: 1, in: table)
            try await run.settled("the inspector to name the next release") {
                run.calls("storageInspector.setId").last == "rel-row-2"
            }

            // Core owes the release the selection now names.
            #expect(try Self.listsFile(of: "rel-row-1", in: run))
            #expect(try !run.lists("Select a release"))
            #expect(
                run.app.line.handOn(read: "StorageInspectorSubscription")
            )
            try await run.settled("the inspector to list the second file") {
                try Self.listsFile(of: "rel-row-2", in: run)
            }
            #expect(try !Self.listsFile(of: "rel-row-1", in: run))
        }
    }

    @Test("A release that cannot be read leaves the inspector saying why")
    func aReleaseThatCannotBeReadEmptiesTheInspector() async throws {
        try await StorageManagerFixture.open(takesKey: false) { run, table in
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the inspector to list the first file") {
                try Self.listsFile(of: "rel-row-1", in: run)
            }
            run.app.handle.fakeTransfers.storage.failInspector(
                of: "rel-row-2",
                with: StorageManagerFixture.busy
            )
            try HostedInput.click(row: 1, in: table)

            try await run.settled("the inspector to say why") {
                try run.lists(StorageManagerFixture.busyWords)
            }
            #expect(try !Self.listsFile(of: "rel-row-1", in: run))
        }
    }

    @Test("Retry reads a release again after its read failed")
    func retryReadsAFailedReleaseAgain() async throws {
        try await StorageManagerFixture.open(takesKey: false) { run, table in
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the inspector to list the first file") {
                try Self.listsFile(of: "rel-row-1", in: run)
            }
            let storage = run.app.handle.fakeTransfers.storage
            storage.failInspector(
                of: "rel-row-2",
                with: StorageManagerFixture.busy
            )
            try HostedInput.click(row: 1, in: table)
            try await run.settled("the inspector to say why") {
                try run.lists(StorageManagerFixture.busyWords)
            }
            storage.failInspector(of: "rel-row-2", with: nil)

            let over = try await run.overBudget(
                .storageManager(.retryUnreadRelease)
            ) {
                try run.press("Retry")
            }

            try await run.settled("the inspector to list the second file") {
                try Self.listsFile(of: "rel-row-2", in: run)
            }
            #expect(try !run.lists(StorageManagerFixture.busyWords))
            #expect(
                run.calls("storageInspector.setId")
                    == ["", "rel-row-1", "rel-row-2", "rel-row-2"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A filter that lists no selected release empties the inspector")
    func filterChangeDropsTheInspectorsRelease() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the inspector to list the file") {
                    try Self.listsFile(of: "rel-row-1", in: run)
                }
                run.app.line.hold(read: "StorageInspectorSubscription")
                run.app.line.hold(call: "storageIds")
                try run.key(.a, modifiers: .command)
                try await run.settled()

                try run.press("Cloud", as: .tab)
                try await run.settled()
                // Core owes what it says about the new list, and the release
                // stays.
                #expect(try Self.listsFile(of: "rel-row-1", in: run))

                run.app.line.release(call: "StorageInspectorSubscription")
                try await run.settled("the inspector to ask for a release") {
                    try run.lists("Select a release")
                }

                // What core still owed for the releases left behind arrives.
                run.app.line.release(call: "storageIds")
                try await run.settled()
                #expect(try run.lists("Select a release"))
                #expect(try !Self.listsFile(of: "rel-row-1", in: run))
            }
        }
    }

    @Test("An inspector opened on a selected release waits for it")
    func anInspectorOpenedOnASelectedReleaseWaitsForIt() async throws {
        try await StorageManagerFixture.open(
            takesKey: false,
            inspectorPresented: false
        ) { run, table in
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: 0, in: table)
            try await run.settled("the release to be selected") {
                table.selectedRowIndexes == [0]
            }
            run.app.line.hold(read: "StorageInspectorSubscription")
            try run.press("Inspector")
            try await run.settled()

            // Core owes what the inspector says about the selected release.
            #expect(try !run.lists("Select a release"))
            run.app.line.release(call: "StorageInspectorSubscription")
            try await run.settled("the inspector to list the file") {
                try Self.listsFile(of: "rel-row-1", in: run)
            }
        }
    }

    /// Whether the inspector lists the file of the release `id` names.
    static func listsFile(of id: String, in run: HarnessWindow) throws -> Bool {
        let file = StorageManagerFixture.audioName(of: id)
        return try run.nodes().contains { run.isRow($0, titled: file) }
    }
}
