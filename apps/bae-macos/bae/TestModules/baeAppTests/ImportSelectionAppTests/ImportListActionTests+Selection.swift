import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The bulk pane's actions on both of the Found tab's rows.
extension ImportListActionTests {
    @Test("Skip selected moves the Found selection to Skipped")
    func skipsSelection() async throws {
        try await runs(
            SelectionAction(
                action: .skip,
                control: "Skip selected 2",
                interaction: .skipSelection,
                after: Self.answer(rows: [], pending: 0, skipped: 2),
                offered: .restore
            )
        ) { run throws in
            #expect(try run.lists("Nothing here yet"))
            #expect(try run.element(named: "Found, 0", as: .tab) != nil)
            #expect(try run.element(named: "Skipped, 2", as: .tab) != nil)
            #expect(
                try run.element(named: "Restore to pending 2", as: .button)
                    != nil
            )
        }
    }

    @Test("Identify selected looks the Found selection up")
    func identifiesSelection() async throws {
        try await runs(
            SelectionAction(
                action: .identify,
                control: "Identify selected 2",
                interaction: .identifySelection,
                after: bothRowsFound(),
                offered: .cancelIdentification
            )
        ) { run throws in
            #expect(
                try run.element(
                    named: "Stop identifying selected 2",
                    as: .button
                ) != nil
            )
        }
    }

    @Test("Import on the Found selection imports it")
    func importsSelection() async throws {
        try await runs(
            SelectionAction(
                action: .import,
                control: "Import 2",
                interaction: .importSelection,
                after: bothRowsFound(),
                offered: .cancelImport
            )
        ) { run throws in
            #expect(
                try run.element(
                    named: "Cancel import of selected 2",
                    as: .button
                ) != nil
            )
        }
    }

    /// One action of the bulk pane on the Found selection: `control` runs
    /// `action`, which `interaction` budgets, and core then answers the list
    /// `after` and a selection that offers `offered`.
    struct SelectionAction {
        let action: BridgeCandidateAction
        let control: String
        let interaction: ImportListInteraction
        let after: FakeImportList.Answer
        let offered: BridgeCandidateAction
    }

    private static let titles = ["Release 01", "Release 02"]

    /// The Found tab with both rows.
    private func bothRowsFound() -> FakeImportList.Answer {
        Self.answer(
            rows: Self.titles.map { ImportListFixture.item($0) },
            pending: 2,
            skipped: 0
        )
    }

    /// Selects both of the Found tab's rows, presses the control of
    /// `selected`, and `check` reads what the window shows then.
    private func runs(
        _ selected: SelectionAction,
        check: (HarnessWindow) throws -> Void
    ) async throws {
        let keys = Self.titles.map { ImportListFixture.key(for: $0) }
        let current = Recorded(bothRowsFound())
        let acted = Recorded(false)
        let fixture = Self.fixture(for: .pending, current: current)
        let prepare = { (fake: FakeImport) in
            Self.prepare(
                fake.list,
                for: selected,
                keys: keys,
                current: current,
                acted: acted
            )
        }
        try await ImportListFixture.open(answers: fixture, prepare: prepare) {
            run in
            try await selectBothRows(in: run)
            let button = try run.control(selected.control)
            let request = try run.importRequest()
            let over = try await run.overBudget(
                .importList(selected.interaction),
                settling: "\(selected.control) to run on both rows",
                until: { acted.value }
            ) {
                try HostedInput.click(button, in: run.window)
            }
            try check(run)
            let encoded = keys.map { $0.base64EncodedString() }
            #expect(run.calls("importList.selectionActionProgress") == [""])
            #expect(
                run.calls("importList.runSelectionAction")
                    == ["\(request), \(selected.action), \(encoded)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Core's answers to the selection's action: the selection offers the
    /// action, and once it runs on `keys` the list answers `selected.after`.
    private static func prepare(
        _ list: FakeImportList,
        for selected: SelectionAction,
        keys: [Data],
        current: Recorded<FakeImportList.Answer>,
        acted: Recorded<Bool>
    ) {
        let before = selection(offering: selected.action)
        let after = selection(offering: selected.offered)
        list.allKeys.change { $0 = { _ in keys } }
        list.selectionSummary.change {
            $0 = { _ in acted.value ? after : before }
        }
        list.selectionAction.change {
            $0 = { [weak list] request, action, chosen in
                guard let list, request.view.tab == .pending,
                    action == selected.action, chosen == keys
                else {
                    throw unexpectedAction
                }
                current.change { $0 = selected.after }
                acted.change { $0 = true }
                list.publish(selected.after, for: request)
                list.publishSelection(after)
                return []
            }
        }
    }

    private static func selection(offering action: BridgeCandidateAction)
        -> BridgeSelectionSummary
    {
        .init(
            count: 2,
            single: nil,
            offers: [
                .fixture(action, count: 2, enabled: true),
                .fixture(.revealFolder, count: 2, enabled: true),
            ]
        )
    }
}

/// The import screen's commands from a row's menu.
extension ImportListActionTests {
    @Test("A row's Clear metadata asks first, and runs once the person agrees")
    func aQuestionSendsNoCallUntilItsAnswer() async throws {
        let command = "Clear metadata"
        try await Self.openRows(offering: .clearMetadata) { run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                try await Self.openFirstRowMenu(containing: command, in: run)
                let asked = try await run.overBudget(
                    .importList(.askToClearRowMetadata),
                    settling: "the question to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try OpenMenu.press(command)
                }
                #expect(run.calls("importList.runSelectionAction").isEmpty)
                #expect(table.selectedRowIndexes.isEmpty)
                let alert = try #require(run.window.attachedSheet)
                let request = try run.importRequest()
                let ran = try await run.overBudget(
                    .importList(.clearRowMetadata),
                    settling: "the folder's metadata to be cleared",
                    until: {
                        run.window.attachedSheet == nil
                            && !run.calls("importList.runSelectionAction")
                                .isEmpty
                    }
                ) {
                    HostedInput.press(
                        try run.button("\(command) (1)", of: alert)
                    )
                }
                let encoded = [Self.keys[0].base64EncodedString()]
                #expect(
                    run.calls("importList.runSelectionAction") == [
                        "\(request), \(BridgeCandidateAction.clearMetadata), \(encoded)"
                    ]
                )
                #expect(table.selectedRowIndexes == [0])
                let over = asked + ran
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A row's Reveal in Finder shows the folder core names")
    func aRowRevealsItsFolders() async throws {
        let command = "Reveal in Finder"
        try await Self.openRows(offering: .revealFolder) { run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                try await Self.openFirstRowMenu(containing: command, in: run)
                let over = try await run.overBudget(
                    .importList(.revealRow),
                    settling: "the folder to be shown",
                    until: { !run.panels.revealed.isEmpty }
                ) {
                    try OpenMenu.press(command)
                }
                #expect(run.panels.revealed == [Self.folders[0]])
                #expect(
                    run.calls("import.candidateSourceFolders") == [
                        Self.keys[0].base64EncodedString()
                    ]
                )
                #expect(table.selectedRowIndexes.isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// The person cannot choose from two menus in one turn, so the test asks
    /// for each row's action as its menu's item does.
    @Test("Of two rows' actions asked for at once, the first alone runs")
    func twoRowsAskedForAtOnceKeepOneRun() async throws {
        try await Self.openRows(offering: .skip) { run in
            let table = try ImportListFixture.table(in: run)
            let coordinator = try #require(
                table.delegate as? ImportCandidateTableCoordinator
            )
            let offers = try Self.rows(offering: .skip)
                .map { item in
                    guard case .candidate(_, let row, _) = item else {
                        throw Self.unexpectedAction
                    }
                    return try #require(
                        coordinator.actions.menuOffers(row).offers.first
                    )
                }
            let request = try run.importRequest()
            let over = try await run.overBudget(
                .importList(.skipTwoRows),
                settling: "one action to run",
                until: {
                    !run.calls("importList.runSelectionAction").isEmpty
                }
            ) {
                for offer in offers {
                    coordinator.actions.onPerform(offer)
                }
            }
            let encoded = [Self.keys[0].base64EncodedString()]
            #expect(
                run.calls("importList.runSelectionAction") == [
                    "\(request), \(BridgeCandidateAction.skip), \(encoded)"
                ]
            )
            #expect(table.selectedRowIndexes == [0])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A row's Skip does nothing when the typed album title is refused")
    func aSelectionActionWhoseFieldIsNotStoredSendsNothing() async throws {
        let command = "Skip"
        try await Self.openPane(offering: [.skip], refusingTitle: true) {
            run in
            try await run.withKeyFocus {
                try await ImportPaneFixture.typeAlbumTitle(
                    "Edited Album Title",
                    in: run
                )
                run.app.line.hold(call: "import.setCandidateEditField")
                try await Self.openFirstRowMenu(containing: command, in: run)
                let over = try await run.overBudget(
                    .importList(.skipRowOverRefusedTitle),
                    settling: "the refusal to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try OpenMenu.press(command)
                    try await run.settled("the title to be sent") {
                        !run.calls("import.setCandidateEditField").isEmpty
                    }
                    #expect(
                        run.app.line.handOnHeld(
                            call: "import.setCandidateEditField"
                        )
                    )
                }
                #expect(run.calls("importList.runSelectionAction").isEmpty)
                try await run.closeAlert(
                    saying: try #require(
                        DisplayError(ImportPaneFixture.titleRefusal)
                    )
                    .line
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test(
        "Leaving Import drops a folder still to be shown, and an Import goes on"
    )
    func leavingTheViewEndsARevealAndNoWrite() async throws {
        let reveal = "Reveal in Finder"
        try await Self.openPane(offering: [.revealFolder, .import]) { run in
            try await run.withKeyFocus {
                try await ImportPaneFixture.typeAlbumTitle(
                    "Edited Album Title",
                    in: run
                )
                run.app.line.hold(call: "import.setCandidateEditField")
                run.app.line.hold(call: "import.candidateSourceFolders")
                try await Self.openFirstRowMenu(containing: reveal, in: run)
                let over = try await run.overBudget(
                    .importList(.leaveImportWhileRevealingAndImporting),
                    settling: "the Library to show",
                    until: { run.target.uiStore.activeSection == .library }
                ) {
                    try OpenMenu.press(reveal)
                    try await run.settled("the folder to be asked for") {
                        !run.calls("import.candidateSourceFolders").isEmpty
                    }
                    try await Self.openFirstRowMenu(
                        containing: "Import",
                        in: run
                    )
                    try OpenMenu.press("Import")
                    try await run.settled("the title to be sent") {
                        !run.calls("import.setCandidateEditField").isEmpty
                    }
                    #expect(run.calls("importList.runSelectionAction").isEmpty)
                    try run.press("Library", as: .tab)
                    try await run.settled("the Library to show") {
                        run.target.uiStore.activeSection == .library
                    }
                    #expect(
                        !run.app.line.waitingCalls.contains {
                            $0.name == "import.candidateSourceFolders"
                        }
                    )
                    #expect(
                        run.app.line.handOnHeld(
                            call: "import.setCandidateEditField"
                        )
                    )
                }
                #expect(run.calls("importList.runSelectionAction").count == 1)
                #expect(run.panels.revealed.isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A third press of Reveal in Finder replaces the second")
    func aThirdPressReplacesTheSecond() async throws {
        let call = "importList.selectionSourceFolders"
        let folders = Self.folders
        try await ImportPaneFixture.openInMainWindow(offers: []) { fake in
            ImportPaneFixture.addSecondFolder(
                to: fake,
                offeringBoth: .revealFolder
            )
            fake.list.allKeys.change {
                $0 = { _ in
                    [ImportPaneFixture.key, ImportPaneFixture.secondKey]
                }
            }
            fake.list.selectionFolders.change { $0 = { _ in folders } }
        } _: { run in
            try await selectBothRows(in: run)
            try await run.withKeyFocus {
                run.app.line.hold(call: call)
                let button = try run.control("Reveal in Finder 2")
                for press in 1...2 {
                    try HostedInput.click(button, in: run.window)
                    try await run.settled("press \(press) to ask core") {
                        run.calls(call).count == press
                    }
                }
                let over = try await run.overBudget(
                    .importList(.revealSelectionAgain),
                    settling: "the third press to ask core",
                    until: { run.calls(call).count == 3 }
                ) {
                    try HostedInput.click(button, in: run.window)
                }
                #expect(
                    run.app.line.waitingCalls.count { $0.name == call } == 1
                )
                try run.press("Library", as: .tab)
                try await run.settled("the Library to show") {
                    run.target.uiStore.activeSection == .library
                }
                #expect(!run.app.line.handOnHeld(call: call))
                try await run.settled()
                #expect(run.panels.revealed.isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    private static let keys = titles.map { ImportListFixture.key(for: $0) }

    /// The folder core names for each of the two rows.
    private static let folders = titles.map { Data("/imports/\($0)".utf8) }

    /// The Found tab's two rows, whose menus offer `action`.
    private static func rows(offering action: BridgeCandidateAction)
        -> [BridgeImportListItem]
    {
        titles.map {
            ImportListFixture.item(
                $0,
                offers: [.fixture(action, count: 1, enabled: true)]
            )
        }
    }

    /// The Import screen over the two rows, whose menus offer `action`, with
    /// core's answers to it on the first.
    private static func openRows(
        offering action: BridgeCandidateAction,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportListFixture.open(
            answers: ImportPaneFixture.fixture(rows: rows(offering: action))
        ) { fake in
            fake.sourceFolders.change { $0 = [keys[0]: [folders[0]]] }
            fake.candidates.candidates.change { candidates in
                for (key, title) in zip(keys, titles) {
                    candidates[key] = .init(
                        MappingFixtures.reads(
                            mapping: nil,
                            candidateKey: key,
                            folderName: title
                        )
                    )
                }
            }
            fake.list.selectionSummary.change {
                $0 = { selected in
                    .init(
                        count: 1,
                        single: selected.first.map { .candidate(key: $0) },
                        offers: []
                    )
                }
            }
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await body(run)
        }
    }

    /// The main window on the Import section, with the pane open on the one
    /// folder, whose row's menu offers `actions`. Core refuses the album
    /// title when `refusingTitle` says so.
    private static func openPane(
        offering actions: [BridgeCandidateAction],
        refusingTitle: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await ImportPaneFixture.openInMainWindow(
            offers: actions.map { .fixture($0, count: 1, enabled: true) }
        ) { fake in
            ImportPaneFixture.storeTitleAndImport(
                on: fake,
                refusingTitle: refusingTitle
            )
            fake.sourceFolders.change {
                $0 = [ImportPaneFixture.key: [folders[0]]]
            }
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        } _: { run in
            try await body(run)
        }
    }
}
