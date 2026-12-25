import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The panes of a folder that was imported and of a combined release.
extension ImportWindowPaneTests {
    @Test("An imported folder shows its release, which View in library opens")
    func showsTheReleaseAnImportMade() async throws {
        try await Self.open(ImportPaneFixture.imported()) { run in
            try await Self.selectImportedFolder(in: run)

            let over = try await run.overBudget(
                .importPane(.viewImportedAlbum),
                settling: "the album to be asked for",
                until: { run.target.uiStore.activeSection == .library }
            ) {
                try run.press("View in library")
            }

            #expect(run.target.uiStore.selectedAlbumId == "album-1")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The editor stays when the imported release moves to another album")
    func keepsTheEditorOfAReleaseThatMovesToAnotherAlbum() async throws {
        try await Self.open(ImportPaneFixture.imported()) { run in
            try await Self.selectImportedFolder(in: run)
            let candidates = run.handle.fakeImport.candidates
            var moved = try #require(
                candidates.candidates.value[ImportPaneFixture.key]
            )
            moved.head.importStatus = .complete(
                release: BridgeImportedRelease(
                    releaseId: "release-1",
                    albumId: "album-2"
                )
            )

            let moving = try await run.overBudget(
                .importPane(.moveImportedReleaseToAlbum)
            ) {
                candidates.deliver(moved, for: ImportPaneFixture.key)
            }
            #expect(run.calls("openReleaseEdit") == ["release-1"])
            #expect(try run.element(named: "Save", as: .button) != nil)
            #expect(moving.isEmpty, "\(moving.joined(separator: "\n"))")

            let viewing = try await run.overBudget(
                .importPane(.viewImportedAlbum),
                settling: "the album to be asked for",
                until: { run.target.uiStore.activeSection == .library }
            ) {
                try run.press("View in library")
            }
            #expect(run.target.uiStore.selectedAlbumId == "album-2")
            #expect(viewing.isEmpty, "\(viewing.joined(separator: "\n"))")
        }
    }

    @Test("Retry reads an imported release again and shows its editor")
    func retriesTheReadOfAnImportedRelease() async throws {
        let failure = BridgeError.Diagnostic(
            category: .import,
            detail: "the release would not read"
        )
        try await Self.open(
            ImportPaneFixture.imported(openFailure: failure)
        ) { run in
            let table = try ImportListFixture.table(in: run)
            try await run.withKeyFocus {
                try HostedInput.click(row: 0, in: table)
                try await run.settled("the failed read to show") {
                    try run.element(named: "Retry", as: .button) != nil
                }
            }
            #expect(try run.element(named: "Save", as: .button) == nil)

            let over = try await run.overBudget(
                .importPane(.retryImportedRelease),
                settling: "the release's editor to show",
                until: {
                    try run.element(named: "Save", as: .button) != nil
                }
            ) {
                try run.press("Retry")
            }

            #expect(
                run.calls("openReleaseEdit") == ["release-1", "release-1"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A combined release's source folders menu reveals the one picked")
    func showsAFolderOfACombinedRelease() async throws {
        try await ImportPaneFixture.open(
            candidate: Self.combinedCandidate
        ) { run in
            #expect(try run.lists("Combined folders"))
            // The menu takes the Mac's key focus for its life.
            try await run.withKeyFocus {
                let opening = try await run.overBudget(
                    .importPane(.openSourceFolders),
                    settling: "the menu to open",
                    until: { OpenMenu.line("Disc 2") != nil }
                ) {
                    try run.press("Source folders", as: .popUpButton)
                }
                #expect(opening.isEmpty, "\(opening.joined(separator: "\n"))")

                let picking = try await run.overBudget(
                    .importPane(.revealSourceFolder),
                    settling: "the folder to be revealed",
                    until: { !run.panels.revealed.isEmpty }
                ) {
                    try OpenMenu.press("Disc 2")
                }
                #expect(picking.isEmpty, "\(picking.joined(separator: "\n"))")
            }
            #expect(
                run.panels.revealed == [ImportListFixture.key(for: "Disc 2")]
            )
        }
    }

    @Test("Keep as separate releases selects the releases it made")
    func keepsTheFoldersAsSeparateReleases() async throws {
        let separate = "importList.separateSelection"
        try await ImportPaneFixture.open(
            candidate: Self.combinedCandidate
        ) { fake in
            ImportPaneFixture.addSecondFolder(to: fake)
            fake.list.separation.change {
                $0 = { _ in
                    [ImportPaneFixture.key, ImportPaneFixture.secondKey]
                }
            }
        } _: { run in
            let table = try ImportListFixture.table(in: run)

            let over = try await run.overBudget(
                .importPane(.separateShownRelease),
                settling: "the releases to be selected",
                until: { try run.lists("2 selected") }
            ) {
                try run.press(BridgeCandidateAction.separate.rowLabel)
            }

            #expect(run.calls(separate).count == 1, "\(run.calls(separate))")
            #expect(table.selectedRowIndexes == [0, 1])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The fixture's folder read from the folders Disc 1 and Disc 2, which
    /// core offers to separate.
    private static var combinedCandidate: FakeImportCandidates.Candidate {
        var candidate = ImportPaneFixture.candidate
        candidate.head.partCount = 2
        candidate.head.candidate.parts = ["Disc 1", "Disc 2"]
            .map {
                BridgeReleasePart(
                    folderPath: ImportListFixture.key(for: $0),
                    name: $0
                )
            }
        candidate.head.live.offers = [
            .fixture(.separate, count: 1, enabled: true)
        ]
        return candidate
    }

    /// Selects the imported folder's row and returns once its release's
    /// editor shows.
    private static func selectImportedFolder(
        in run: HarnessWindow
    ) async throws {
        let table = try ImportListFixture.table(in: run)
        // The table takes a click as the key window's.
        try await run.withKeyFocus {
            let over = try await run.overBudget(
                .importPane(.openImportedFolder),
                settling: "the release's editor to show",
                until: {
                    try run.element(named: "Save", as: .button) != nil
                }
            ) {
                try HostedInput.click(row: 0, in: table)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
        #expect(run.calls("openReleaseEdit") == ["release-1"])
    }
}
