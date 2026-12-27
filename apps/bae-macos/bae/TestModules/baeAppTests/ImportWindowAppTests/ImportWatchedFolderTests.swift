import BaeKit
import FakeCore
import Foundation
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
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

    @Test("Reveal in Finder shows the watched folder")
    func showInFileManagerRevealsAWatchedFolder() async throws {
        try await ImportListFixture.open { run in
            try await run.withKeyFocus {
                let command = "Reveal in Finder"
                try await run.openImportMenu(showing: "Imports")
                try OpenMenu.press("Imports")
                try await run.settled("the watched folder commands to show") {
                    OpenMenu.line(command) != nil
                }
                let calls = run.app.line.calls.all.count
                let over = try await run.overBudget(
                    .importList(.revealWatchedFolder),
                    settling: "the menu to close",
                    until: { OpenMenu.lines() == nil }
                ) {
                    try OpenMenu.press(command)
                }
                #expect(
                    run.panels.revealed == [ImportListFixture.watched.path]
                )
                #expect(run.app.line.calls.all.count == calls)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("VoiceOver hears a folder's scan state with its line")
    func readsAFoldersScanState() async throws {
        let detail = "No space left on device (os error 28)"
        let failure = BridgeError.Diagnostic(
            category: .diskFull,
            detail: detail
        )
        let prepare = { (fake: FakeImport) in
            fake.folders.change {
                $0.statuses += [
                    .init(
                        folder: Self.folder,
                        status: .scanning(onNetworkVolume: false)
                    ),
                    .init(
                        folder: Self.otherFolder,
                        status: .failed(
                            error: failure,
                            onNetworkVolume: false
                        )
                    ),
                ]
            }
        }
        try await ImportListFixture.open(prepare: prepare) { run in
            try await run.withKeyFocus {
                try await run.openImportMenu(showing: Self.folder.name)
                #expect(
                    [Self.folder, Self.otherFolder]
                        .map {
                            OpenMenu.line($0.name)?.accessibilityValue()
                                as? String
                        }
                        == [
                            localizedCoreString("ui.import.scan.activity"),
                            "\(BridgeErrorCategory.diskFull.localizedLine)\n"
                                + detail,
                        ]
                )
                try run.key(.escape)
                try await run.settled("the watched folders menu to close") {
                    OpenMenu.lines() == nil
                }
            }
        }
    }

    private func performsFolderAction(
        _ action: FakeImport.FolderAction,
        named command: String,
        interaction: ImportListInteraction
    ) async throws {
        let prepare = { (fake: FakeImport) in configure(fake, for: action) }
        try await ImportListFixture.open(prepare: prepare) { run in
            try await run.withKeyFocus {
                try await run.openImportMenu(showing: "Imports")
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

                try await run.openImportMenu(showing: "Imports")
                if action == .refreshWatchedFolder {
                    try OpenMenu.press(Self.folder.name)
                    try await run.settled("Refresh to be available again") {
                        OpenMenu.line("Refresh")?.isAccessibilityEnabled()
                            == true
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
    }

    private static let folder = BridgeWatchedFolder(
        path: Data("/incoming".utf8),
        pathText: "/incoming",
        name: "Incoming"
    )

    private static let otherFolder = BridgeWatchedFolder(
        path: Data("/archive".utf8),
        pathText: "/archive",
        name: "Archive"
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
