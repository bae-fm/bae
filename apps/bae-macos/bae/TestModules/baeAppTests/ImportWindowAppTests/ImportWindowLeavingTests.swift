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
                try await Self.openHeaderMenu(containing: command, in: run)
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

    private static func showLibrary(in run: HarnessWindow) async throws {
        try run.press("Library", as: .tab)
        try await run.settled("the Library to show") {
            run.target.uiStore.activeSection == .library
        }
    }

    private static func openHeaderMenu(
        containing command: String,
        in run: HarnessWindow
    ) async throws {
        let table = try ImportSelectionInteractionTests.table(in: run)
        let bounds = table.rect(ofRow: 0)
        let point = table.convert(
            NSPoint(x: bounds.midX, y: bounds.midY),
            to: nil
        )
        try run.rightClick(
            at: CGPoint(x: point.x, y: run.window.frame.height - point.y)
        )
        try await run.settled("the header's menu to open") {
            OpenMenu.line(command) != nil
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
