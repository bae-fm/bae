import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §9, *Across the apps*: leaving a screen does not stop a write the
/// person started there. Each test leaves the Import section of the main
/// window while core has yet to run the command.
@MainActor
@Suite("Writes left on the Import screen", .serialized)
struct ImportWindowLeavingTests {
    @Test("Import goes on after the person switches to the Library")
    func importingGoesOnAfterSwitching() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: ImportPaneFixture.handle { fake in
                fake.candidates.write.change { $0 = { _, before in before } }
            },
            minimumCardRows: 0
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await ImportPaneFixture.selectFolder(in: run)
            let start = try run.control("Import")
            run.app.line.hold(call: "import.startImport")
            let over = try await run.overBudget(
                .importPane(.leaveImportWhileStarting),
                settling: "the Library to show",
                until: { run.target.uiStore.activeSection == .library }
            ) {
                try HostedInput.click(start, in: run.window)
                try await run.settled("the import to be asked for") {
                    !run.calls("import.startImport").isEmpty
                }
                try await Self.showLibrary(in: run)
                #expect(
                    run.app.line.handOnHeld(call: "import.startImport"),
                    "Leaving Import ended the import"
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Import waiting for a field starts nothing once the person leaves")
    func leavingWhileTheFieldIsStoredImportsNothing() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: ImportPaneFixture.handle { fake in
                ImportPaneFixture.storeTitleAndImport(on: fake)
            },
            minimumCardRows: 0,
            // Never advanced, so the press asks for the write, not a pause.
            debounceClock: ManualClock()
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await ImportPaneFixture.selectFolder(in: run)
            try await run.withKeyFocus {
                try await ImportPaneFixture.typeAlbumTitle(
                    "Edited Album Title",
                    in: run
                )
                run.app.line.hold(call: "import.setCandidateEditField")
                let start = try run.control("Import")
                let over = try await run.overBudget(
                    .importPane(.leaveImportWhileTitleStored),
                    settling: "the Library to show",
                    until: {
                        run.target.uiStore.activeSection == .library
                    }
                ) {
                    try HostedInput.click(start, in: run.window)
                    try await run.settled("the title to be sent") {
                        !run.calls("import.setCandidateEditField").isEmpty
                    }
                    try await Self.showLibrary(in: run)
                    #expect(
                        run.app.line.handOnHeld(
                            call: "import.setCandidateEditField"
                        ),
                        "Leaving Import ended the title's write"
                    )
                }
                #expect(run.calls("import.startImport").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A combine goes on after the person leaves, and they stay away")
    func combiningGoesOnAfterSwitching() async throws {
        let handle = ImportListFixture.handle(answers: Self.groups) { fake in
            fake.combine.change {
                $0 = { _ in ImportListFixture.key(for: "Combined") }
            }
        }
        try await GridWindow.openFake(
            .landscape,
            handle: handle,
            minimumCardRows: 0
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled("the folder's header to show") {
                try run.element(named: "Folder group", as: .button) != nil
            }
            let command = "Combine as one release"
            run.app.line.hold(call: "import.combineFolder")
            // The row's menu takes the Mac's key focus for its life.
            try await run.withKeyFocus {
                try await ImportListActionTests.openFirstRowMenu(
                    containing: command,
                    in: run
                )
                let over = try await run.overBudget(
                    .importList(.leaveImportWhileCombining),
                    settling: "the Library to stay",
                    until: { run.target.uiStore.activeSection == .library }
                ) {
                    try OpenMenu.press(command)
                    try await run.settled("the combine to be asked for") {
                        !run.calls("import.combineFolder").isEmpty
                    }
                    try await Self.showLibrary(in: run)
                    #expect(
                        run.app.line.handOnHeld(call: "import.combineFolder"),
                        "Leaving Import ended the combine"
                    )
                }
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
            #expect(run.target.uiStore.activeSection == .library)
        }
    }

    @Test("A save refused for track data after the person leaves shows why")
    func aPaneSaveRefusedAfterSwitchingShows() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .trackDataWouldBeLost,
            detail: "The save deletes track data."
        )
        try await GridWindow.openFake(
            .landscape,
            handle: Self.imported { _, _ in throw refusal },
            minimumCardRows: 0
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            let table = try ImportListFixture.table(in: run)
            // The table takes a click as the key window's, and the alert
            // takes the keys.
            try await run.withKeyFocus {
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the imported release's editor") {
                    try run.element(named: "Save", as: .button) != nil
                }
                let save = try run.control("Save")
                run.app.line.hold(call: "saveReleaseEdit")
                let over = try await run.overBudget(
                    .importPane(.leaveImportWhileSavingRelease),
                    settling: "the failed save to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try HostedInput.click(save, in: run.window)
                    try await run.settled("the save to be asked for") {
                        !run.calls("saveReleaseEdit").isEmpty
                    }
                    try await Self.showLibrary(in: run)
                    #expect(
                        run.app.line.handOnHeld(call: "saveReleaseEdit"),
                        "Leaving Import ended the save"
                    )
                }
                let alert = try #require(
                    run.window.attachedSheet,
                    "The failure showed no alert"
                )
                let line = try #require(DisplayError(refusal)).line
                #expect(
                    try run.alertWords(in: alert)
                        .contains { $0.contains("Save failed: \(line)") }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
                HostedInput.press(try run.button("OK", of: alert))
                try await run.settled("the alert to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    /// The pane fixture's folder once imported, whose editor saves with
    /// `save`.
    private static func imported(save: @escaping FakeReleaseEditing.Save)
        -> FakeAppHandle
    {
        let releaseId = "release-1"
        var candidate = ImportPaneFixture.candidate
        candidate.head.importStatus = .complete(
            release: BridgeImportedRelease(
                releaseId: releaseId,
                albumId: "album-1"
            )
        )
        let handle = ImportPaneFixture.handle(candidate: candidate)
        let preview = PreviewData.releaseEdit(trackCount: 2)
        var opening = FakeReleaseEditSnapshot(
            values: preview.values,
            pressingOffers: PreviewData.pressingOffers
        )
        // Save is on from the start, with nothing to type first.
        opening.changed = true
        opening.head = preview.draft.head
        handle.seedReleaseEditing(
            FakeReleaseEditing(
                line: handle.line,
                releaseId: releaseId,
                opening: opening,
                change: { form, _ in form },
                save: save
            )
        )
        return handle
    }

    private static func showLibrary(in run: HarnessWindow) async throws {
        try run.press("Library", as: .tab)
        try await run.settled("the Library to show") {
            run.target.uiStore.activeSection == .library
        }
    }

    /// The Found tab with one folder that can be read as one release.
    private static let groups: FakeImportList.Fixture = {
        let header = PreviewData.groupHeader(
            key: BridgeFolderReleaseDecisionKey(
                watchedFolderPath: Data("/imports".utf8),
                relativeFolder: Data("Folder group".utf8)
            ),
            name: "Folder group",
            combinable: true,
            entryCount: 1
        )
        let rows: [BridgeImportListItem] = [
            .groupHeader(header: header),
            ImportListFixture.item(
                "Release 02",
                group: .init(header: header, last: true)
            ),
        ]
        return .init(
            summary: .init(hasWatchedFolders: true, hasGroups: true),
            entries: [],
            list: { _ in
                .init(
                    rows: rows,
                    count: .init(
                        rows: UInt64(rows.count),
                        narrowed: nil,
                        tabs: .init(pending: 1, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .inPlace, left: []) }
        )
    }()
}
