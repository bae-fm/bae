import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Find online while the newly selected folder's identification is read. Spec
/// §3.2.
extension FindOnlineCommandTests {
    @Test("Find online keeps the folder before's results until the next's show")
    func findOnlineKeepsThePreviousFoldersResultsUntilTheNextOnesReadsAnswer()
        async throws
    {
        let lastRead = Self.runtimeRead
        let reads = Self.runtimeSubscribe
        try await ImportPaneFixture.openInMainWindow(
            candidate: Self.onFindOnline()
        ) { fake in
            Self.addSecondFolderOnFindOnline(to: fake)
        } _: { run in
            try await run.withKeyFocus {
                try await Self.showMatches(in: run)
                let table = try ImportListFixture.table(in: run)
                run.app.line.hold(read: lastRead)
                let overLeaving = try await run.overBudget(
                    .importPane(.leaveFindOnlineForAFolderBeingRead),
                    settling: "the second folder's results to be read",
                    until: { run.calls(reads).count == 2 }
                ) {
                    try HostedInput.click(row: 1, in: table)
                }
                #expect(try run.lists(Self.firstPressing))
                #expect(
                    try run.element(named: "Back", as: .button)?.enabled
                        == false
                )
                let overPress = try await run.overBudget(
                    .importPane(.pressPreviousFoldersMatch)
                ) {
                    try ImportPaneFixture.pick(Self.firstPressing, in: run)
                }
                #expect(run.calls(Self.selectCall).isEmpty)
                // The folder's line is the second folder's already.
                try run.press("Reveal in Finder")
                try await run.settled()
                #expect(
                    run.panels.revealed == [ImportPaneFixture.secondKey]
                )

                let overShowing = try await run.overBudget(
                    .importPane(.showTheSecondFoldersResults)
                ) {
                    #expect(run.app.line.handOn(read: lastRead))
                }
                run.app.line.release(call: lastRead)
                #expect(try !run.lists(Self.firstPressing))
                #expect(
                    try run.element(named: "Back", as: .button)?.enabled
                        == true
                )
                let overReturning = try await Self.returnFromADraft(
                    table: table,
                    in: run
                )
                let over =
                    overLeaving + overPress + overShowing + overReturning
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    private static let runtimeRead = "CandidateRuntimeSubscription"
    private static let runtimeSubscribe = "import.subscribeCandidateRuntime"

    /// Leaves the second folder's Find online for its draft, then selects the
    /// first folder, which shows nothing of the second one's results. Answers
    /// the views over their budgets.
    private static func returnFromADraft(
        table: NSTableView,
        in run: HarnessWindow
    ) async throws -> [String] {
        let lastRead = runtimeRead
        let reads = runtimeSubscribe
        // A catalog number that only the second folder's matches list.
        let secondFoldersPressing = "AL-1234"
        oweMatches(
            PreviewData.searchGroupsManualBridge,
            of: ImportPaneFixture.secondKey,
            on: run.app.handle.fakeImport
        )
        try await run.settled("the second folder's matches to list") {
            try run.lists(secondFoldersPressing)
        }

        // From a draft, Find online has no folder to keep.
        try run.press("Back")
        try await run.settled("the second folder's draft to show") {
            try run.element(named: "Back", as: .button) == nil
        }
        run.app.line.hold(read: lastRead)
        let firstFolderRead: @MainActor @Sendable () -> Bool = {
            run.calls(reads).count == 3
        }
        let overReturning = try await run.overBudget(
            .importPane(.returnToFindOnlineFromADraft),
            settling: "the first folder's results to be read",
            until: firstFolderRead
        ) {
            try HostedInput.click(row: 0, in: table)
        }
        #expect(try !run.lists(secondFoldersPressing))
        #expect(run.app.line.handOn(read: lastRead))
        try await run.settled()
        return overReturning
    }
}
