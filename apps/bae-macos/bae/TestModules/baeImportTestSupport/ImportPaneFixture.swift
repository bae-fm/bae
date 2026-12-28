import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import Fixtures
@testable import ImportWindow
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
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

    /// `candidate` read from the folders Disc 1 and Disc 2, which core offers
    /// to separate.
    static func combined(
        _ candidate: FakeImportCandidates.Candidate
    ) -> FakeImportCandidates.Candidate {
        var combined = candidate
        combined.head.partCount = 2
        combined.head.candidate.parts = ["Disc 1", "Disc 2"]
            .map {
                BridgeReleasePart(
                    folderPath: ImportListFixture.key(for: $0),
                    name: $0
                )
            }
        combined.head.live.offers = [
            .fixture(.separate, count: 1, enabled: true)
        ]
        return combined
    }

    /// How many times the window asked the fake for the picture `source`.
    static func pictureCalls(
        of source: BridgeCoverImageSource,
        in run: HarnessWindow
    ) -> Int {
        run.calls("picture")
            .filter { $0.hasPrefix("\(source), ") }
            .count
    }

    /// Opens the window with `candidate` as the folder's reads, `prepare`'s
    /// answers on the fake, `people` as its artist searches' answers,
    /// `pictureBytes` as its pictures and `debounceClock` for its waits on
    /// typing, selects the folder's row, and runs `body` once
    /// its pane shows the draft. `takesKey` is the window's
    /// (`HarnessWindow.open`).
    static func open(
        takesKey: Bool = true,
        candidate: FakeImportCandidates.Candidate = ImportPaneFixture.candidate,
        people: FakePeopleState? = nil,
        pictureBytes: Data? = nil,
        debounceClock: any Clock<Duration> = ContinuousClock(),
        prepare: (FakeImport) -> Void = { _ in },
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await HarnessWindow.open(
            takesKey: takesKey,
            handle: handle(
                candidate: candidate,
                people: people,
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

    /// Opens the pane in the main window, which shows the app's alerts, with
    /// `offers` in the folder's row menu, `prepare`'s answers on the fake and
    /// `pictureBytes` as its pictures.
    /// A pause in typing ends only when a caller advances `debounceClock`;
    /// until then a field sends its text only when a command or a focus change
    /// asks.
    static func openInMainWindow(
        takesKey: Bool = true,
        candidate: FakeImportCandidates.Candidate = ImportPaneFixture.candidate,
        offers: [BridgeSelectionOffer] = [],
        people: FakePeopleState? = nil,
        pictureBytes: Data? = nil,
        debounceClock: ManualClock = ManualClock(),
        prepare: (FakeImport) -> Void,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await GridWindow.openFake(
            .landscape,
            hosting: takesKey ? .mainWindow : .mainWindowWithoutKeyFocus,
            handle: handle(
                candidate: candidate,
                offers: offers,
                people: people,
                pictureBytes: pictureBytes,
                prepare: prepare
            ),
            minimumCardRows: 0,
            debounceClock: debounceClock
        ) { run in
            run.target.uiStore.navigateToImport()
            try await run.settled()
            try await selectFolder(in: run)
            try await body(run)
        }
    }

    /// A fake core whose Found folder is this fixture's, with `offers` in its
    /// row's menu, `prepare`'s answers on its import, `people` as its artist
    /// searches' answers and `pictureBytes` as its pictures.
    static func handle(
        candidate: FakeImportCandidates.Candidate = ImportPaneFixture.candidate,
        offers: [BridgeSelectionOffer] = [],
        people: FakePeopleState? = nil,
        pictureBytes: Data? = nil,
        prepare: (FakeImport) -> Void = { _ in },
        gallery: (
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        )? = nil
    ) -> FakeAppHandle {
        ImportListFixture.handle(
            answers: fixture(
                rows: [ImportListFixture.item(title, offers: offers)]
            ),
            people: people,
            pictureBytes: pictureBytes,
            prepare: { fake in
                fake.list.selectionSummary.change {
                    $0 = { _ in
                        .init(
                            count: 1,
                            single: .candidate(key: key),
                            offers: []
                        )
                    }
                }
                fake.candidates.candidates.change { $0 = [key: candidate] }
                prepare(fake)
            },
            gallery: gallery
        )
    }

    /// Selects the folder's row and returns once its pane shows the draft.
    static func selectFolder(in run: HarnessWindow) async throws {
        let table = try ImportListFixture.table(in: run)
        try await run.withKeyFocusIfWindowTakesKey {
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

    /// Types `title` over the album title, whose field keeps the focus. The
    /// window has the key focus.
    static func typeAlbumTitle(
        _ title: String,
        in run: HarnessWindow
    ) async throws {
        try await type(
            title,
            into: try run.control("Album title", as: .textField),
            named: "Album title",
            in: run
        )
    }

    /// Types `text` over all of `field`, named `name`, which keeps the focus.
    /// The window has the key focus.
    static func type(
        _ text: String,
        into field: AccessibilityTree.Node,
        named name: String,
        in run: HarnessWindow
    ) async throws {
        try HostedInput.click(field, in: run.window)
        try await run.settled("the \(name) field to take the keys") {
            run.isEditingText
        }
        let editor = try #require(run.window.firstResponder as? NSTextView)
        editor.selectAll(nil)
        try HostedInput.type(text, in: run.window)
        try await run.settled()
    }

    nonisolated static let importStep = BridgeImportStep.preparing(
        step: .validatingSourceFiles
    )
    nonisolated static let titleRefusal = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The title cannot be stored."
    )

    /// Core's answers to the album title's write and to the import.
    static func storeTitleAndImport(
        on fake: FakeImport,
        refusingTitle: Bool = false
    ) {
        fake.candidates.write.change {
            $0 = { command, candidate in
                var after = candidate
                switch command {
                case .setEditField(.albumTitle, let value):
                    if refusingTitle { throw titleRefusal }
                    after.summary?.metadataDraft.albumTitle = value
                case .startImport:
                    after.head.importStatus = .importing(step: importStep)
                default:
                    throw unexpected(command)
                }
                return after
            }
        }
    }

    nonisolated static func unexpected(
        _ command: FakeImportCandidates.Command
    ) -> BridgeError {
        .Diagnostic(
            category: .internal,
            detail: "Unexpected pane command: \(command)"
        )
    }

    /// The list's answer with `rows`, each of which waits in the Found tab.
    public static func answer(rows: [BridgeImportListItem])
        -> FakeImportList.Answer
    {
        .init(
            rows: rows,
            count: .init(
                rows: UInt64(rows.count),
                narrowed: nil,
                tabs: .init(
                    pending: UInt32(rows.count),
                    done: 0,
                    skipped: 0
                )
            )
        )
    }

    /// A library with a watched folder whose import list has `rows`.
    public static func fixture(rows: [BridgeImportListItem])
        -> FakeImportList.Fixture
    {
        let answer = answer(rows: rows)
        return FakeImportList.Fixture(
            summary: .init(hasWatchedFolders: true, hasGroups: false),
            entries: [],
            list: { _ in answer },
            change: { _, _, _ in .init(opening: .top, left: []) }
        )
    }
}

/// The fixture's folder once imported.
extension ImportPaneFixture {
    /// The fixture's folder once imported into the album `album-1`, whose
    /// release's editor opens, after failing once with `openFailure` when
    /// given, and saves with `save`. `gallery` answers the reads of the
    /// release's pictures.
    static func imported(
        openFailure: BridgeError? = nil,
        save: FakeReleaseEditing.Save? = nil,
        gallery: (
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        )? = nil
    ) -> FakeAppHandle {
        let releaseId = "release-1"
        var candidate = ImportPaneFixture.candidate
        candidate.head.importStatus = .complete(
            release: BridgeImportedRelease(
                releaseId: releaseId,
                albumId: "album-1"
            )
        )
        let handle = ImportPaneFixture.handle(
            candidate: candidate,
            gallery: gallery
        )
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
                save: save,
                openFailure: openFailure
            )
        )
        return handle
    }
}

/// Tables and pictures for the pane, and what a test reads of it.
extension ImportPaneFixture {
    /// The fixture's folder, whose flat table is `runs` and whose pictures are
    /// `images`.
    static func candidate(
        runs: [BridgeTrackTableRun],
        images: [BridgeMappingImage] = []
    ) -> FakeImportCandidates.Candidate {
        FakeImportCandidates.Candidate(
            MappingFixtures.reads(
                mapping: PreviewMappingTable(
                    images: images,
                    trackSides: [MappingFixtures.flatSide(runs)],
                    files: [],
                    untitledTrackCount: 0
                ),
                candidateKey: key,
                folderName: title
            )
        )
    }

    /// The folder's head arrives with other audio files, which cancels the
    /// folder's pick.
    static func changeTheAudio(in run: HarnessWindow) throws {
        let candidates = run.app.handle.fakeImport.candidates
        var candidate = try #require(candidates.candidates.value[key])
        candidate.head.candidate.fileMetadataIdentity = "other-audio"
        candidates.deliver(candidate, for: key)
    }

    /// The controls of the pane beside the list, each as its role and its
    /// name, in the order a screen reader reads them.
    static func paneControls(in run: HarnessWindow) throws -> [String] {
        let list = try #require(
            ImportListFixture.table(in: run).enclosingScrollView
        )
        let edge = list.convert(list.bounds, to: nil).maxX
        let roles: [HarnessWindow.Role] = [.button, .popUpButton, .textField]
        let names = Set(roles.map(\.rawValue))
        return try run.nodes()
            .filter {
                names.contains($0.role) && run.frame(of: $0).minX >= edge
            }
            .map { "\($0.role): \(run.names($0).first ?? "")" }
    }
}
