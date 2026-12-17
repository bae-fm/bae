import BaeKit
import FakeCore
import Foundation
import Testing

@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Watched folder commands in Import")
struct ImportWatchedFolderTests {
    @Test("Refresh reaches the watched folder and becomes available again")
    func refreshesFolder() async throws {
        try await performsFolderAction(
            .refreshWatchedFolder,
            named: "Refresh",
            interaction: .refreshFolder
        )
    }

    @Test("Removing a watched folder removes it from the menu")
    func removesFolder() async throws {
        try await performsFolderAction(
            .removeWatchedFolder,
            named: "Remove folder",
            interaction: .removeFolder
        )
    }

    private func performsFolderAction(
        _ action: FakeImport.FolderAction,
        named command: String,
        interaction: ImportListInteraction
    ) async throws {
        let prepare = { (fake: FakeImport) in configure(fake, for: action) }
        try await ImportListFixture.open(prepare: prepare) { run in
            try await openFolderMenu(in: run)
            try OpenMenu.press(Self.folder.name)
            try await run.settled("the watched folder commands to show") {
                OpenMenu.line(command) != nil
            }
            try #require(
                OpenMenu.line(command)?.isAccessibilityEnabled() == true
            )
            let over = try await run.overBudget(
                .importList(interaction),
                settling: "the watched folder command to finish",
                until: { OpenMenu.lines() == nil }
            ) {
                try OpenMenu.press(command)
            }
            #expect(
                run.handle.fakeImport.folderCalls.all == [
                    .init(action: action, path: Self.folder.path)
                ]
            )
            #expect(try run.lists("Release 01"))

            try await openFolderMenu(in: run)
            #expect(OpenMenu.line("Imports") != nil)
            if action == .refreshWatchedFolder {
                try OpenMenu.press(Self.folder.name)
                try await run.settled("Refresh to be available again") {
                    OpenMenu.line("Refresh")?.isAccessibilityEnabled() == true
                }
            }
            else {
                #expect(OpenMenu.line(Self.folder.name) == nil)
            }
            try run.key(.escape)
            try await run.settled("the watched folders menu to close") {
                OpenMenu.lines() == nil
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func openFolderMenu(in run: GridWindow) async throws {
        let menu = try run.importMenu()
        try #require(menu.accessibilityPerformPress())
        try await run.settled("the watched folders to show") {
            OpenMenu.line("Imports") != nil
        }
    }

    private static let folder = BridgeWatchedFolder(
        path: Data("/incoming".utf8),
        pathText: "/incoming",
        name: "Incoming"
    )

    private func configure(
        _ fake: FakeImport,
        for action: FakeImport.FolderAction
    ) {
        let folder = Self.folder
        let existing = fake.folders.value
        fake.folders.change {
            $0.statuses.append(
                .init(folder: folder, status: .notScanned)
            )
        }
        var refreshed = existing
        refreshed.statuses.append(
            .init(folder: folder, status: .complete(onNetworkVolume: false))
        )
        let after = action == .refreshWatchedFolder ? refreshed : existing
        fake.folderChange.change {
            $0 = { received, path in
                guard received == action, path == folder.path else {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail:
                            "Unexpected watched folder action \(received) for \(path)."
                    )
                }
                return after
            }
        }
    }
}
