import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The import window over one Found folder, drafted from the release it is
/// linked to, with its row selected and its pane open.
@MainActor
enum ImportPaneFixture {
    nonisolated static let title = "Release 01"
    nonisolated static let key = ImportListFixture.key(for: title)
    static var encodedKey: String { key.base64EncodedString() }

    /// The folder's reads as the pane opens them.
    static let candidate = FakeImportCandidates.Candidate(
        MappingFixtures.reads(
            mapping: nil,
            candidateKey: key,
            folderName: title
        )
    )

    /// Opens the window with `candidate` as the folder's reads, `prepare`'s
    /// answers on the fake, `pictureBytes` as its pictures and `debounceClock`
    /// for its waits on typing, selects the folder's row, and runs `body` once
    /// its pane shows the draft.
    static func open(
        candidate: FakeImportCandidates.Candidate = ImportPaneFixture.candidate,
        pictureBytes: Data? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        prepare: (FakeImport) -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            handle: handle(
                candidate: candidate,
                pictureBytes: pictureBytes,
                prepare: prepare
            ),
            debounceClock: debounceClock
        ) {
            ImportListFixture.window
        } _: { run in
            // The main window shows the Import screen on the Import section.
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await selectFolder(in: run)
            try await body(run)
        }
    }

    /// A fake core whose Found folder is this fixture's, with `prepare`'s
    /// answers on its import and `pictureBytes` as its pictures.
    static func handle(
        candidate: FakeImportCandidates.Candidate = ImportPaneFixture.candidate,
        pictureBytes: Data? = nil,
        prepare: (FakeImport) -> Void = { _ in }
    ) -> FakeAppHandle {
        ImportListFixture.handle(
            answers: fixture(row: ImportListFixture.item(title)),
            pictureBytes: pictureBytes
        ) { fake in
            fake.list.selectionSummary.change {
                $0 = { _ in
                    .init(count: 1, single: .candidate(key: key), offers: [])
                }
            }
            fake.candidates.candidates.change { $0 = [key: candidate] }
            prepare(fake)
        }
    }

    /// Selects the folder's row and returns once its pane shows the draft.
    static func selectFolder(in run: HarnessWindow) async throws {
        let table = try ImportSelectionInteractionTests.table(in: run)
        // The table takes a click as the key window's.
        try await run.withKeyFocus {
            try HostedInput.click(row: 0, in: table)
            try await run.settled()
        }
        try #require(
            run.calls("importCandidateLeftOut.setId") == [encodedKey],
            "the pane reads the folder: \(run.app.line.calls.all)"
        )
        try #require(
            try run.element(named: "Automatic", as: .button) != nil,
            "the pane shows the draft: \(run.shownWords())"
        )
    }

    /// The Found tab with the folder's `row` alone.
    private static func fixture(row: BridgeImportListItem)
        -> FakeImportList.Fixture
    {
        FakeImportList.Fixture(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { _ in
                .init(
                    rows: [row],
                    count: .init(
                        rows: 1,
                        narrowed: nil,
                        tabs: .init(pending: 1, done: 0, skipped: 0)
                    )
                )
            },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }
}
