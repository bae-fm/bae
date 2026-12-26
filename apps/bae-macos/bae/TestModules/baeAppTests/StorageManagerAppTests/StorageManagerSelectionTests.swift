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

    @Test("The window opens with no release selected")
    func aWindowOpensWithNothingSelected() async throws {
        try await StorageManagerFixture.open { run, table in
            #expect(table.selectedRowIndexes.isEmpty)
            #expect(Self.lastSelection(run) == "[]")
            let asksForOne = try run.lists("Select a release")
            #expect(asksForOne)
        }
    }

    @Test("Command-A selects each release of the list")
    func commandASelectsTheWholeList() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                let over = try await run.overBudget(
                    .storageManager(.selectAll),
                    settling: "the releases to be selected",
                    until: { table.selectedRowIndexes == [0, 1, 2, 3] }
                ) {
                    try run.key(.a, modifiers: .command)
                }
                #expect(
                    Self.lastSelection(run)
                        == "[\"rel-row-1\", \"rel-row-2\", \"rel-row-3\", \"rel-row-4\"]"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A click on the selected release ends the range core is reading")
    func aClickOnTheSelectedReleaseEndsTheRangeOnItsWay() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the first release to be selected") {
                    table.selectedRowIndexes == [0]
                }
                run.app.line.hold(call: "storageIdsBetween")
                try HostedInput.click(row: 2, in: table, modifiers: .shift)
                try await run.settled()

                let over = try await run.overBudget(
                    .storageManager(.selectRelease),
                    settling: "the first release to be selected alone",
                    until: { table.selectedRowIndexes == [0] }
                ) {
                    try HostedInput.click(row: 0, in: table)
                    // AppKit selects a clicked row of several selected ones
                    // alone only once no second click can follow.
                    try await Wait.until(
                        "AppKit to select the clicked row",
                        notices: [
                            Wait.Notice(
                                NSTableView.selectionDidChangeNotification,
                                of: table
                            )
                        ]
                    ) {
                        table.selectedRowIndexes == [0]
                    }
                }
                #expect(
                    !run.app.line.waitingCalls.contains {
                        $0.name == "storageIdsBetween"
                    }
                )
                #expect(table.selectedRowIndexes == [0])
                #expect(Self.lastSelection(run) == "[\"rel-row-1\"]")
                #expect(run.calls("storageIdsBetween").count == 1)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A menu takes no actions from an answer about an earlier selection")
    func selectionAnswerForRowsNoLongerSelectedOffersNoAction() async throws {
        try await StorageManagerFixture.open(inspectorPresented: false) {
            run,
            table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                let line = run.app.line
                /// Waits for the app to ask core about `ids`, whose answer
                /// waits in the fake.
                func asked(_ ids: String) async throws {
                    try await Wait.untilIdle(
                        before: ContinuousClock.now.advanced(by: .seconds(5)),
                        file: #filePath,
                        line: #line
                    ) {
                        Self.lastSelection(run) == ids
                    }
                }
                let over = try await run.overBudget(
                    .storageManager(.openRowMenuWhileCoreReads),
                    settling: "the menu to offer the release's actions",
                    until: { OpenMenu.line("Move to cloud") != nil }
                ) {
                    // The cloud release, then the one on this Mac, whose menu
                    // opens before core answers for either.
                    try HostedInput.click(row: 1, in: table)
                    try await asked("[\"rel-row-2\"]")
                    try HostedInput.click(row: 0, in: table)
                    try await asked("[\"rel-row-1\"]")
                    try run.rightClick(row: 0, in: table)
                    try #require(line.handOnNext())
                    try await Wait.untilIdle(
                        before: ContinuousClock.now.advanced(by: .seconds(5)),
                        file: #filePath,
                        line: #line
                    ) {
                        line.onTheirWay == 0
                    }
                    #expect(OpenMenu.line("Inspect") != nil)
                    #expect(OpenMenu.line("Pin") == nil)
                    #expect(OpenMenu.line("Move to cloud") == nil)
                }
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
