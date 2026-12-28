import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// *Keep as separate releases* pressed on a release that the list no longer
/// selects, while core has yet to answer the read of the new selection. Spec
/// §3.6.
extension ImportPaneWriteTests {
    @Test(
        "Keep as separate releases does nothing once another tab is picked"
    )
    func separatingAReleaseNoLongerSelectedCallsNothing() async throws {
        let separate = "importList.separateSelection"
        let summary = "ImportSelectionSubscription"
        try await ImportPaneFixture.openInMainWindow(
            candidate: ImportPaneFixture.combined(
                ImportPaneFixture.candidateWithAnUnboundSheet
            )
        ) {
            fake in
            let found = ImportPaneFixture.answer(
                rows: [ImportListFixture.item(ImportPaneFixture.title)]
            )
            let skipped = ImportPaneFixture.answer(rows: [])
            fake.list.fixture.change {
                $0 = .init(
                    summary: .init(hasWatchedFolders: true, hasGroups: false),
                    entries: [],
                    list: { request in
                        request.view.tab == .skipped ? skipped : found
                    },
                    change: { _, _, selected in
                        .init(opening: .top, left: selected)
                    }
                )
            }
        } _: { run in
            try await run.withKeyFocus {
                let button = try run.control(
                    BridgeCandidateAction.separate.rowLabel
                )
                run.app.line.hold(read: summary)
                try run.press("Skipped, 0", as: .tab)
                try await run.settled("the tab to take the release out") {
                    run.handle.fakeImport.list.selectionWrites.all.last == []
                }
                let over = try await run.overBudget(
                    .importPane(.separateAfterFolderLeft)
                ) {
                    try HostedInput.press(button, in: run.window)
                }
                #expect(run.calls(separate).isEmpty, "\(run.calls(separate))")
                #expect(run.app.line.handOn(read: summary))
                try await run.settled()
                #expect(try run.lists("Select a folder"))
                let separateButton = try run.enabledControl(
                    of: .button,
                    in: run.window,
                    subject: run.subject
                ) { $0 == BridgeCandidateAction.separate.rowLabel }
                #expect(separateButton == nil)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
