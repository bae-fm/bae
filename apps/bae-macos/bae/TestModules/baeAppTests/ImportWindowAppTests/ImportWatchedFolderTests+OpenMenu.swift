import BaeKit
import FakeCore
import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeWorkBudgets

/// The open menu as the folders and the filter's counts change under it.
extension ImportWatchedFolderTests {
    @Test("An open folder stays open as the filter's counts move")
    func anOpenFolderStaysOpenAsTheCountsMove() async throws {
        let prepare = { (fake: FakeImport) in
            fake.folderChange.change {
                $0 = { _, _ in fake.folders.value }
            }
        }
        try await ImportListFixture.open(prepare: prepare) { run in
            try await run.withKeyFocus {
                try await run.openImportsSubmenu()
                run.handle.fakeImport.list.publishFilterEntries([
                    .init(filter: .inProgress, count: 1, selectable: true)
                ])
                try await run.settled("the counts to move") {
                    OpenMenu.line("In progress (1)") != nil
                }
                let removeFolder = try #require(
                    OpenMenu.line("Remove folder"),
                    "The menu shows \(OpenMenu.titles())."
                )
                let place = removeFolder.accessibilityFrame()

                run.publishFolders(before: [Self.downloads])
                try await run.settled("Downloads to show") {
                    OpenMenu.line(Self.downloads.name) != nil
                }
                #expect(
                    OpenMenu.line("Remove folder")?.accessibilityFrame()
                        == place
                )
                let over = try await run.overBudget(
                    .importList(.removeFolder),
                    settling: "the watched folder command to finish",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try OpenMenu.press("Remove folder")
                }
                #expect(
                    run.handle.fakeImport.folderCalls.all == [
                        .init(
                            action: .removeWatchedFolder,
                            path: ImportListFixture.watched.path
                        )
                    ]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A folder removed while it is open closes, and the menu stays")
    func aRemovedFolderClosesAndTheMenuStaysOpen() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                try await run.openImportsSubmenu()
                ImportListFixture.unwatch(run.handle.fakeImport)
                run.publishFolders()
                try await run.settled("the folder to leave the menu") {
                    OpenMenu.line(ImportListFixture.watched.name) == nil
                }
                #expect(OpenMenu.line("Remove folder") == nil)
                #expect(OpenMenu.line("Add a folder\u{2026}") != nil)
                try run.key(.escape)
                try await run.settled("the import menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("A folder that arrives shows in an open menu, as wide as it needs")
    func aFolderThatArrivesShowsInAnOpenMenu() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                try await run.openImportMenu(showing: "Imports")
                let narrow = try Self.lineWidth()
                run.publishFolders(after: [Self.longNamed])
                try await run.settled("the folder to show") {
                    OpenMenu.line(Self.longNamed.name) != nil
                }
                let titles = OpenMenu.titles()
                let add = try #require(
                    titles.firstIndex(of: "Add a folder\u{2026}")
                )
                #expect(
                    Array(titles[add...(add + 2)]) == [
                        "Add a folder\u{2026}", "Imports", Self.longNamed.name,
                    ]
                )
                let widened = try Self.lineWidth()
                #expect(widened > narrow)

                try run.key(.escape)
                try await run.settled("the import menu to close") {
                    OpenMenu.lines() == nil
                }
                try await run.openImportMenu(showing: Self.longNamed.name)
                #expect(try Self.lineWidth() == widened)
                try run.key(.escape)
                try await run.settled("the import menu to close again") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    @Test("The highlight stays on its line as a folder arrives")
    func theHighlightStaysOnItsLineAsAFolderArrives() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                try await run.openImportMenu(showing: "Imports")
                // Up from no highlight goes to the last line that can be
                // chosen, the folder Imports.
                try run.key(.upArrow)
                run.publishFolders(before: [Self.downloads])
                try await run.settled("Downloads to show") {
                    OpenMenu.line(Self.downloads.name) != nil
                }
                #expect(
                    OpenMenu.line("Imports")?.isAccessibilitySelected() == true
                )
                try run.key(.escape)
                try await run.settled("the import menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    private static let downloads = BridgeWatchedFolder(
        path: Data("/downloads".utf8),
        pathText: "/downloads",
        name: "Downloads"
    )

    private static let longNamed = BridgeWatchedFolder(
        path: Data("/attic".utf8),
        pathText: "/attic",
        name: "Downloads from the old drive in the attic, still to be sorted"
    )

    /// How wide the open menu draws its lines.
    private static func lineWidth() throws -> CGFloat {
        try #require(OpenMenu.line("Add a folder\u{2026}"))
            .accessibilityFrame().width
    }
}

extension HarnessWindow {
    /// Opens the import menu and the submenu of the folder Imports.
    fileprivate func openImportsSubmenu() async throws {
        try await openImportMenu(showing: "Imports")
        try OpenMenu.press("Imports")
        try await settled("the folder's lines to show") {
            OpenMenu.line("Remove folder") != nil
        }
    }

    /// Sends the app the watched folders it has, with `before` ahead of them
    /// and `after` behind them.
    fileprivate func publishFolders(
        before: [BridgeWatchedFolder] = [],
        after: [BridgeWatchedFolder] = []
    ) {
        func scanned(_ folder: BridgeWatchedFolder)
            -> BridgeWatchedFolderScanStatus
        {
            .init(folder: folder, status: .complete(onNetworkVolume: false))
        }
        var scans = handle.fakeImport.folders.value
        scans.statuses =
            before.map(scanned) + scans.statuses + after.map(scanned)
        handle.fakeImport.publishScans(scans, scanning: [])
    }
}
