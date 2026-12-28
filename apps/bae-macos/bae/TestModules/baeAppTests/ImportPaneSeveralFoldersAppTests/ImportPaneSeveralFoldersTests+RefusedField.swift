import AppKit
import BaeKit
import BaeKitViews
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A command over the folder whose title core has already refused, which sends
/// the title that the field still shows. Spec §3.6.
extension ImportPaneSeveralFoldersTests {
    enum CommandOverRefusedTitle: CaseIterable {
        /// *Skip* from the row's menu, over the second folder.
        case skip
        /// *Keep as separate releases* on the pane, over the first folder.
        case keepAsSeparateReleases

        var row: Int {
            switch self {
            case .skip: 1
            case .keepAsSeparateReleases: 0
            }
        }

        var budget: ImportPaneInteraction {
            switch self {
            case .skip: .refuseSkippedFolderTitleAgain
            case .keepAsSeparateReleases: .refuseSeparatedFolderTitleAgain
            }
        }

        var call: String {
            switch self {
            case .skip: "importList.runSelectionAction"
            case .keepAsSeparateReleases: "importList.separateSelection"
            }
        }
    }

    @Test(
        "A command whose folder's title core refuses again shows that folder and does nothing",
        arguments: CommandOverRefusedTitle.allCases
    )
    func aRefusedFieldShowsTheCommandsFolder(
        _ command: CommandOverRefusedTitle
    ) async throws {
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await ImportPaneFixture.openInMainWindow(
            candidate: ImportPaneFixture.combined(
                ImportPaneFixture.candidateWithAnUnboundSheet
            )
        ) { fake in
            ImportPaneFixture.answerPendingWrites(
                on: fake,
                refusing: false,
                refusingLater: .typedTitle
            )
            ImportPaneFixture.addSecondFolder(to: fake, offering: .skip)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
            fake.list.separation.change {
                $0 = { _ in [ImportPaneFixture.key] }
            }
        } _: { run in
            try await run.withKeyFocus {
                let title = LaterChange.typedTitle.call
                let table = try ImportListFixture.table(in: run)
                try await Self.sendTheRefusedTitleAgain(
                    by: command,
                    over: table,
                    saying: refusal.line,
                    in: run
                )
                try HostedInput.click(row: 1 - command.row, in: table)
                try await run.settled()

                let over = try await run.overBudget(
                    .importPane(command.budget),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    #expect(run.app.line.handOnHeld(call: title))
                }
                try await run.settled()
                #expect(table.selectedRowIndexes == [command.row])
                #expect(run.calls(command.call).isEmpty)
                try await run.closeAlert(saying: refusal.line)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Types a title into the pane of the command's folder, which core refuses,
    /// and then picks `command` over that folder, which sends the title that
    /// the field still shows.
    private static func sendTheRefusedTitleAgain(
        by command: CommandOverRefusedTitle,
        over table: NSTableView,
        saying refusal: String,
        in run: HarnessWindow
    ) async throws {
        let title = LaterChange.typedTitle.call
        if command == .skip {
            try await ImportPaneFixture.showSecondFolder(in: run)
        }
        run.app.line.hold(call: title)
        try await ImportPaneFixture.typeAlbumTitle(
            LaterChange.title,
            in: run
        )
        try HostedInput.keyDown(.return, in: run.window)
        try await run.settled("the title to be sent") {
            run.calls(title).count == 1
        }
        #expect(run.app.line.handOnHeld(call: title))
        try await run.settled("the refusal to show") {
            run.window.attachedSheet != nil
        }
        try await run.closeAlert(saying: refusal)

        switch command {
        case .skip:
            try run.rightClick(row: command.row, in: table)
            try await OpenMenu.choose(
                BridgeCandidateAction.skip.rowLabel
            )
        case .keepAsSeparateReleases:
            try HostedInput.click(
                try run.control(
                    BridgeCandidateAction.separate.rowLabel
                ),
                in: run.window
            )
        }
        try await run.settled("the title to be sent again") {
            run.calls(title).count == 2
        }
    }
}
