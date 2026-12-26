import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import BaeKitViews
@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A row's menu as a screen reader's command for a menu opens it.
extension ImportRowMenuTests {
    @Test(
        "VoiceOver's menu command on a release row's cell opens the row's menu"
    )
    func aReaderOpensAReleasesMenuFromItsCell() async throws {
        var row = PreviewData.triageRowDoneImported
        row.cover = nil
        let current = Recorded(
            ImportListActionTests.answer(
                rows: [PreviewData.candidateItem(row)],
                pending: 0,
                done: 1,
                skipped: 0
            )
        )
        let fixture = ImportListActionTests.fixture(
            for: .done,
            current: current
        )
        try await ImportListFixture.open(answers: fixture) { run in
            try run.press("Imported, 1", as: .tab)
            try await run.settled("the imported row to load")
            try await Self.showsRowMenu(containing: "Show in library", in: run)
        }
    }

    @Test(
        "VoiceOver's menu command on a broken folder's cell opens its row's menu"
    )
    func aReaderOpensABrokenFoldersMenuFromItsCell() async throws {
        let folder = ImportListFixture.invalidCandidate(
            "Combined folder",
            separable: true
        )
        try await ImportListFixture.open(
            answers: ImportListFixture.skipped([folder])
        ) { run in
            try run.press("Skipped, 1", as: .tab)
            try await run.settled("the skipped row to load")
            try await Self.showsRowMenu(
                containing: "Keep as separate releases",
                in: run
            )
        }
    }

    @Test(
        "VoiceOver's menu command on a folder group header's cell opens its menu"
    )
    func aReaderOpensAGroupsMenuFromItsHeadersCell() async throws {
        let header = PreviewData.groupHeader(
            key: PreviewData.fieldRecordingsGroupKey,
            name: "Field Recordings",
            combinable: true,
            entryCount: 1
        )
        let current = Recorded(
            ImportListActionTests.answer(
                rows: [
                    .groupHeader(header: header),
                    ImportListFixture.item(
                        "Folder 01",
                        group: BridgeImportGroupMember(
                            header: header,
                            last: true
                        )
                    ),
                ],
                pending: 1,
                skipped: 0
            )
        )
        let fixture = ImportListActionTests.fixture(
            for: .pending,
            current: current
        )
        try await ImportListFixture.open(answers: fixture) { run in
            try await Self.showsRowMenu(
                containing: "Combine as one release",
                in: run
            )
        }
    }

    /// Expects the show-menu action of the first row's cell to open under the
    /// row the lines that a right click on the row opens.
    private static func showsRowMenu(
        containing command: String,
        in run: HarnessWindow
    ) async throws {
        let table = try ImportListFixture.table(in: run)
        let rowView = try #require(
            table.rowView(atRow: 0, makeIfNecessary: false)
        )
        // The row's menu takes the Mac's key focus for its life.
        try await run.withKeyFocus {
            try await ImportListActionTests.openFirstRowMenu(
                containing: command,
                in: run
            )
            let lines = OpenMenu.titles()
            try run.key(.escape)
            try await run.settled("the menu to close") {
                OpenMenu.lines() == nil
            }

            let under = run.window.convertToScreen(
                rowView.convert(rowView.bounds, to: nil)
            )
            let cell = try #require(
                try AccessibilityTree.elements(
                    of: run.window,
                    roles: [kAXCellRole],
                    subject: "the import list"
                )
                .first
            )
            var actions: CFArray?
            AXUIElementCopyActionNames(cell, &actions)
            #expect(
                (actions as? [String])?.contains(kAXShowMenuAction) == true
            )
            // AppKit reports an error for a table cell's action whether the
            // cell answers yes or no, so the menu that opens shows that the
            // command arrived.
            let over = try await run.overBudget(
                .importList(.openRowMenuFromItsCell),
                settling: "the row's menu to open",
                until: { OpenMenu.lines() != nil }
            ) {
                _ = AXUIElementPerformAction(
                    cell,
                    kAXShowMenuAction as CFString
                )
            }
            #expect(OpenMenu.titles() == lines)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            let menu = try #require(OpenMenu.window())
            // A menu under a view leaves 2 points between them.
            #expect(
                menu.frame.maxY - MacMenuMetrics.shadowRoom == under.minY - 2
            )
            try run.key(.escape)
            try await run.settled("the menu to close") {
                OpenMenu.lines() == nil
            }
        }
    }
}
