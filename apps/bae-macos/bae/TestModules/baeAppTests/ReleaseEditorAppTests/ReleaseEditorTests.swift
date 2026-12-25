import BaeKit
import BaeKitStore
import SwiftUI
import Testing

@testable import AlbumPage
@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

@Suite("Release editor")
struct ReleaseEditorTests {
    @Test("Sheet size follows the host with minimum and maximum bounds")
    func sheetSize() {
        #expect(
            MacAlbumEdit.sheetSize(
                in: CGSize(width: 1_600, height: 1_000)
            ) == CGSize(width: 1_100, height: 920)
        )
        #expect(
            MacAlbumEdit.sheetSize(
                in: CGSize(width: 820, height: 650)
            ) == CGSize(width: 760, height: 600)
        )
        #expect(
            MacAlbumEdit.sheetSize(
                in: CGSize(width: 700, height: 500)
            ) == CGSize(width: 700, height: 500)
        )
    }

    @MainActor
    @Test(
        "A save holds the form opened on what it saved, which Cancel returns to"
    )
    func saveAdvancesTheFormCancelReturnsTo() async throws {
        let release = PreviewData.releaseEdit(trackCount: 2)
        let library = PreviewReleaseLibrary(release: release)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release,
            library: library
        )
        #expect(
            await session.fieldWriter.setField(.albumTitle, "Saved title")
                == .stored
        )

        await withCheckedContinuation { continuation in
            session.save(presence: ScreenPresence(), uiStore: UiStore()) { _ in
                continuation.resume()
            }
        }

        #expect(await library.open().values.albumTitle == "Saved title")
        #expect(session.values.albumTitle == "Saved title")
        try await Wait.until { session.facts.changed == false }

        #expect(
            await session.fieldWriter.setField(.albumTitle, "Unsaved title")
                == .stored
        )
        #expect(session.values.albumTitle == "Unsaved title")
        try await Wait.until { session.facts.changed == true }
        session.cancelChanges()
        try await Wait.until { !session.isBusy }
        #expect(session.values.albumTitle == "Saved title")
        try await Wait.until { session.facts.changed == false }
    }

    @MainActor
    @Test("Save commits the field that still has focus")
    func saveCommitsFocusedField() async throws {
        var release = PreviewData.releaseEdit(trackCount: 2)
        release.values.albumTitle = "Original title"
        let library = PreviewReleaseLibrary(release: release)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release,
            library: library
        )
        try await withTypedTitle(
            "Focused title",
            in: session,
            of: release
        ) {
            await withCheckedContinuation { continuation in
                session.save(presence: ScreenPresence(), uiStore: UiStore()) {
                    _ in continuation.resume()
                }
            }

            #expect(await library.open().values.albumTitle == "Focused title")
        }
    }

    @MainActor
    @Test("Tracks sharing one CUE source keep one caption above their rows")
    func sharedCueSourceKeepsCaption() async throws {
        let files = try await trackTitleFrames(width: 1_000, shared: false)
        let shared = try await trackTitleFrames(width: 1_000, shared: true)
        #expect(shared[0].minY > files[0].minY)
        #expect(
            shared[1].minY - shared[0].minY == files[1].minY - files[0].minY
        )
        #expect(shared[0].minX == files[0].minX)
    }

    @MainActor
    private func trackTitleFrames(
        width: CGFloat,
        shared: Bool
    ) async throws -> [CGRect] {
        let release = Self.twoTrackRelease(shared: shared)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release
        )
        // Tall enough that neither layout scrolls: on a Mac that always shows
        // scroll bars, as CI's runner does, the bar narrows a layout that
        // scrolls, and its columns move left of the ones that fit.
        let size = NSSize(width: width, height: 1_200)
        return try await AppHostedWindow.with(
            ScrollView {
                MacImportTable(
                    sides: release.draft.sides ?? [],

                    actions: ReleaseTrackTableActions(
                        sheetCaption: SheetCaptionActions(
                            open: { _, _ in },
                            place: { _, _ in },
                            bind: { _, _, _ in }
                        ),
                        audition: TrackAuditionActions(
                            preview: { _ in },
                            stopPreview: {},
                            playTrack: { _ in }
                        ),
                        editTrack: { await session.updateTrack($0, $1) },
                        changeTasks: .uncounted
                    ),
                    editingCommands: session.editingCommands
                )
            }
            .background(Theme.background)
            .preferredColorScheme(.dark)
            .frame(width: width, height: size.height, alignment: .topLeading),
            in: .mainWindow,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
            return try release.tracks.map { track in
                let field = try #require(
                    fields.first { $0.stringValue == track.title }
                )
                return field.convert(field.bounds, to: host)
            }
        }
    }

    /// A release of two tracks, each on a file of its own, or both carved by
    /// a sheet from one file when `shared` is true.
    static func twoTrackRelease(shared: Bool) -> PreviewReleaseEdit {
        var release = PreviewData.releaseEdit(trackCount: 2)
        let file = { (index: Int) -> (id: String, name: String) in
            shared
                ? ("disc.flac", "Disc audio.flac")
                : (
                    "track-\(index).flac",
                    "Disc 1/0\(index + 1) A source track with a long filename.flac"
                )
        }
        let rows = release.tracks.enumerated()
            .map { index, track in
                PreviewData.releaseEditRow(
                    track,
                    index: index,
                    source: shared
                        ? .sheetSlice(start: BridgeDurationClock.length(ms: 0))
                        : .file(name: file(index).name)
                )
            }
        // Core lays the tracks a sheet carves out as one run under its
        // caption, and every other track as a run of its own.
        release.draft.sides = [
            BridgeTrackTableSide(
                side: .flat,
                runs: shared
                    ? [
                        .sheet(
                            sheet: discSheet(playing: file(0)),
                            rows: rows
                        )
                    ]
                    : rows.map { .track(row: $0) }
            )
        ]
        return release
    }
}

extension ReleaseEditorTests {
    /// The caption of the CUE sheet that carves both tracks from `file`, its
    /// one line offering that file and the release's rip.
    private static func discSheet(
        playing file: (id: String, name: String)
    ) -> BridgeSheetGroup {
        let line = BridgeSheetReferenceOptions(
            fileReference: "Disc audio.wav",
            bound: BridgeMappingContainer(fileId: file.id, name: file.name),
            options: [
                BridgeSheetBindingOption(
                    fileId: file.id,
                    name: file.name,
                    offer: .offered
                ),
                BridgeSheetBindingOption(
                    fileId: "disc-rip.flac",
                    name: "Disc audio (rip).flac",
                    offer: .offered
                ),
            ]
        )
        return BridgeSheetGroup(
            sheetId: "disc.cue",
            name: "Disc audio.cue",
            bound: .describes(
                container: BridgeMappingContainer(
                    fileId: file.id,
                    name: file.name
                )
            ),
            boundAudio: .one(reference: line),
            unboundReferences: .none,
            assigned: .disc(1),
            sideChoices: BridgeSheetSideChoice.discs(2)
        )
    }
}

extension ReleaseEditorTests {
    @MainActor
    @Test(
        "A save that deletes track data asks first, and saves once the person accepts"
    )
    func saveAsksBeforeDeletingTrackData() async throws {
        var release = PreviewData.releaseEdit(trackCount: 2)
        release.deletesTrackData = true
        let library = PreviewReleaseLibrary(release: release)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release,
            library: library
        )
        #expect(
            await session.fieldWriter.setField(.albumTitle, "Saved title")
                == .stored
        )

        session.save(presence: ScreenPresence(), uiStore: UiStore()) { _ in }
        try await Wait.until { session.asksToDeleteTrackData }
        try await Wait.until { !session.isBusy }
        #expect(session.failure == nil)
        #expect(await library.open().values.albumTitle != "Saved title")

        await withCheckedContinuation { continuation in
            session.save(
                acceptingTrackDataLoss: true,
                presence: ScreenPresence(),
                uiStore: UiStore()
            ) { _ in
                continuation.resume()
            }
        }
        #expect(await library.open().values.albumTitle == "Saved title")
    }

    @MainActor
    @Test("cancel restores the saved form")
    func cancelRestoresSavedForm() async throws {
        var release = PreviewData.releaseEdit(trackCount: 2)
        let fact = BridgePressingFactEdit.area(area: .country(code: "JP"))
        var pressing = release.values.pressing
        pressing.facts.area = .country(code: "JP")
        release.pressingAnswers = [fact: pressing]
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release
        )
        #expect(
            await session.fieldWriter.setField(.albumTitle, "Edited title")
                == .stored
        )
        await session.fieldWriter.setPressingFact(fact)
        try await Wait.until { session.facts.changed == true }

        session.cancelChanges()
        try await Wait.until { !session.isBusy }
        try await Wait.until { session.facts.changed == false }
        #expect(session.values.albumTitle == release.values.albumTitle)
        #expect(session.values.pressing.facts == release.values.pressing.facts)
    }
}

extension ReleaseEditorTests {
    @MainActor
    @Test("The preview form publishes the edited pressing rows")
    func previewPublishesEditedPressingRows() async throws {
        let release = PreviewData.releaseEdit(trackCount: 1)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release
        )
        let barcodes = ["123456789012", ""]

        #expect(
            await session.fieldWriter.changeLabels(
                session.values.pressing.labels.map { .remove(id: $0.label.id) }
                    + [.add]
            ) == .stored
        )
        let label = try #require(session.values.pressing.labels.first).label.id
        #expect(
            await session.fieldWriter.changeLabels([
                .name(id: label, name: "Label C"),
                .catalogNumber(id: label, catalogNumber: "C 1"),
            ]) == .stored
        )
        #expect(
            await session.fieldWriter.changeBarcodes(
                session.values.pressing.barcodes.map {
                    .remove(id: $0.barcode.id)
                } + barcodes.map { _ in .add }
            ) == .stored
        )
        let added = session.values.pressing.barcodes.map(\.barcode.id)
        #expect(
            await session.fieldWriter.changeBarcodes(
                zip(added, barcodes).map { .code(id: $0, code: $1) }
            ) == .stored
        )

        #expect(
            session.values.pressing.labels == [
                BridgeLabelRow(
                    label: BridgeRawLabelEdit(
                        id: label,
                        name: "Label C",
                        catalogNumber: "C 1"
                    ),
                    place: .filledAlone,
                    removalName: "Label C"
                )
            ]
        )
        #expect(
            session.values.pressing.barcodes.map(\.barcode.code) == barcodes
        )
        #expect(
            session.values.pressing.barcodes.map(\.place) == [.first, .last]
        )
        try await Wait.until { session.facts.changed }
    }

    @MainActor
    @Test("a side picked for a sheet reaches the form and shows in the tracks")
    func sidePickedForASheetShowsInTheDraft() async throws {
        let release = Self.twoTrackRelease(shared: true)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release
        )
        try await Wait.until { session.isLoaded }

        session.pickSheetPlace("disc.cue", place: .on(side: .firstOf(2)))
        try await Wait.until { !session.isBusy }
        try await Wait.until {
            guard
                case .sheet(let sheet, _) = session.tracks?.first?
                    .runs.first
            else { return false }
            return sheet.assigned == .disc(2)
        }
    }
}

extension ReleaseEditorTests {
    /// The sheet places the form received, in order.
    actor PlaceLog {
        private(set) var places: [String] = []

        func record(_ sheet: String, _ place: BridgeSheetPlace) {
            switch place {
            case .ignored: places.append("\(sheet) ignored")
            case .on(let side):
                places.append("\(sheet) \(side.medium).\(side.side)")
            }
        }
    }

    @MainActor
    @Test("the Ignored choice and a side pick both reach the form in order")
    func ignoredAndSidePicksReachTheForm() async throws {
        let release = Self.twoTrackRelease(shared: true)
        let library = PreviewReleaseLibrary(release: release)
        let core = PreviewReleaseEditSession(release: release)
        let preview = library.commands(of: core)
        let log = PlaceLog()
        let session = ReleaseMetadataEditSession(
            releaseId: "release-test",
            opened: OpenedReleaseEdit(
                values: release.values,
                facts: release.draft.facts,
                parts: core.parts(),
                form: ReleaseEditFormCommands(
                    setField: preview.setField,
                    changeLabels: preview.changeLabels,
                    changeBarcodes: preview.changeBarcodes,
                    setPressingFact: preview.setPressingFact,
                    editAlbumPeople: preview.editAlbumPeople,
                    changeTrack: preview.changeTrack,
                    apply: preview.apply,
                    applyFileTags: preview.applyFileTags,
                    clear: preview.clear,
                    unlink: preview.unlink,
                    setAlbum: preview.setAlbum,
                    setSheetPlace: { sheet, place in
                        await log.record(sheet, place)
                    },
                    setSheetFile: preview.setSheetFile,
                    facts: preview.facts,
                    cancel: preview.cancel,
                    save: preview.save
                )
            ),
            commands: library.commands()
        )
        try await Wait.until { session.isLoaded }

        session.pickSheetPlace("disc.cue", place: .ignored)
        try await Wait.until { !session.isBusy }
        #expect(await log.places == ["disc.cue ignored"])
        session.pickSheetPlace("disc.cue", place: .on(side: .firstOf(1)))
        try await Wait.until { !session.isBusy }
        #expect(await log.places == ["disc.cue ignored", "disc.cue 1.1"])
    }
}

extension ReleaseEditorTests {
    @MainActor
    @Test("a file picked for a sheet reaches the form and shows in the tracks")
    func filePickedForASheetShowsInTheDraft() async throws {
        let release = Self.twoTrackRelease(shared: true)
        let session = PreviewData.releaseEditSession(
            releaseId: "release-test",
            release: release
        )
        try await Wait.until { session.isLoaded }

        session.pickSheetFile(
            "disc.cue",
            fileReference: "Disc audio.wav",
            audioFileId: "disc-rip.flac"
        )
        try await Wait.until { !session.isBusy }
        try await Wait.until {
            guard
                case .sheet(let sheet, _) = session.tracks?.first?
                    .runs.first,
                case .describes(let source) = sheet.bound
            else { return false }
            return source.name == "Disc audio (rip).flac"
        }
        #expect(session.filesToRead == ["Disc audio (rip).flac"])
    }
}

extension ReleaseEditorTests {
    /// The titles the editor's form takes, in the order they reached it.
    /// This actor writes each title to the form's values and judges it in the
    /// facts the editor reads.
    private actor CoreSession {
        private(set) var titles: [String] = []
        let session: PreviewReleaseEditSession
        private let arrived = Recorded(false)
        nonisolated var firstChangeArrived: Bool { arrived.value }
        private var heldFirstChange: CheckedContinuation<Void, Never>?

        init(release: PreviewReleaseEdit) {
            session = PreviewReleaseEditSession(release: release)
        }

        /// Take a title as the form does: blank is not savable. Returns the
        /// form's values.
        func setTitle(_ title: String) async -> BridgeRawReleaseEdit {
            // The first change is held until the test lets it go, so a later
            // one would land first if the editor didn't wait for it.
            if !firstChangeArrived {
                arrived.change { $0 = true }
                await withCheckedContinuation { heldFirstChange = $0 }
            }
            titles.append(title)
            return await session.change {
                $0.values.albumTitle = title
                $0.draft.facts.invalid = title.isEmpty ? .emptyAlbumTitle : nil
            }
        }

        /// Let the first change take effect.
        func releaseFirstChange() {
            heldFirstChange?.resume()
            heldFirstChange = nil
        }
    }

    @MainActor
    @Test(
        "each change reaches the form in the order the person made it, and the editor shows the form and the facts core sends"
    )
    func changesReachCoreInOrder() async throws {
        let release = PreviewData.releaseEdit(trackCount: 1)
        let core = CoreSession(release: release)
        let library = PreviewReleaseLibrary(release: release)
        let session = editor(
            over: release,
            core: core.session,
            library: library,
            setTitle: { await core.setTitle($0) }
        )

        let writer = session.fieldWriter
        let first = Task { @MainActor in await writer.setField(.albumTitle, "")
        }
        try await Wait.until { core.firstChangeArrived }
        let second = Task { @MainActor in
            await writer.setField(.albumTitle, "Album Title")
        }
        await core.releaseFirstChange()
        #expect(
            await first.value == .stored
        )
        #expect(
            await second.value == .stored
        )
        #expect(await core.titles == ["", "Album Title"])
        #expect(session.values.albumTitle == "Album Title")
        // The editor reads what the form answers after each change returns:
        // the second change's form is the one changed and savable.
        try await Wait.until("the facts of the second change") {
            session.facts.changed == true && session.validationMessage == nil
        }

        #expect(
            await session.fieldWriter.setField(.albumTitle, "") == .stored
        )
        try await Wait.until { session.validationMessage != nil }
        #expect(session.facts.changed == true)
    }
}

extension ReleaseEditorTests {
    private static let refusal = BridgeError.Diagnostic(
        category: .databaseBusy,
        detail: "The title cannot be stored."
    )

    /// An editor over `core`'s form of `release`, which takes a title with
    /// `setTitle`; `saves` counts the saves it is asked for.
    @MainActor
    private func editor(
        over release: PreviewReleaseEdit,
        core: PreviewReleaseEditSession,
        library: PreviewReleaseLibrary,
        saves: Recorded<Int> = Recorded(0),
        setTitle:
            @escaping @Sendable (String) async throws -> BridgeRawReleaseEdit
    ) -> ReleaseMetadataEditSession {
        let preview = library.commands(of: core)
        return ReleaseMetadataEditSession(
            releaseId: "release-test",
            opened: OpenedReleaseEdit(
                values: release.values,
                facts: release.draft.facts,
                parts: core.parts(),
                form: ReleaseEditFormCommands(
                    setField: { _, value in try await setTitle(value) },
                    changeLabels: preview.changeLabels,
                    changeBarcodes: preview.changeBarcodes,
                    setPressingFact: preview.setPressingFact,
                    editAlbumPeople: preview.editAlbumPeople,
                    changeTrack: preview.changeTrack,
                    apply: preview.apply,
                    applyFileTags: preview.applyFileTags,
                    clear: preview.clear,
                    unlink: preview.unlink,
                    setAlbum: preview.setAlbum,
                    setSheetPlace: preview.setSheetPlace,
                    setSheetFile: preview.setSheetFile,
                    facts: preview.facts,
                    cancel: preview.cancel,
                    save: { accepting in
                        saves.change { $0 += 1 }
                        return try await preview.save(accepting)
                    }
                )
            ),
            commands: library.commands()
        )
    }

    /// Mounts the editor's header over `session`, types `title` into the album
    /// title field, which keeps the focus, and runs `body`.
    @MainActor
    private func withTypedTitle(
        _ title: String,
        in session: ReleaseMetadataEditSession,
        of release: PreviewReleaseEdit,
        _ body: () async throws -> Void
    ) async throws {
        let size = NSSize(width: 900, height: 500)
        try await AppHostedWindow.with(
            ReleaseMetadataHeader(
                values: session.values,
                pressingOffers: release.draft.facts.pressingOffers,
                albumPeople: release.draft.albumPeople,
                writer: session.fieldWriter,
                editingCommands: session.editingCommands,
                artistSearch: { _ in .fixed([], answers: UnansweredCount()) },
                cover: { EmptyView() },
                audioFacts: { EmptyView() },
                albumRow: { EmptyView() }
            )
            .frame(width: size.width, height: size.height),
            in: .mainWindow,
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)

            let titleField = try #require(
                SnapshotTestSupport.descendants(of: host)
                    .compactMap { $0 as? NSTextField }
                    .first { $0.stringValue == session.values.albumTitle }
            )
            #expect(HostedInput.focus(titleField, in: window))
            titleField.stringValue = title
            titleField.delegate?.controlTextDidChange?(
                Notification(
                    name: NSControl.textDidChangeNotification,
                    object: titleField
                )
            )
            // The field's focus state follows the responder change a turn
            // later; a command must see the field as focused, as a person's
            // would.
            try await SnapshotTestSupport.settle(host)

            try await body()
        }
    }

    @MainActor
    @Test(
        "A field text refused after the editor closed shows why in an alert",
        AppHost.foreground
    )
    func aRefusedFieldTextAfterClosingShowsAnAlert() async throws {
        // No click reaches this: core's form answers a field's write before a
        // person can close the editor, so the test holds that answer.
        var release = PreviewData.releaseEdit(trackCount: 2)
        release.values.albumTitle = "Original title"
        let (answer, answered) = AsyncStream.makeStream(of: Void.self)
        let asked = Recorded(false)
        let saves = Recorded(0)
        let session = editor(
            over: release,
            core: PreviewReleaseEditSession(release: release),
            library: PreviewReleaseLibrary(release: release),
            saves: saves,
            setTitle: { _ in
                asked.change { $0 = true }
                for await _ in answer { break }
                throw Self.refusal
            }
        )
        let uiStore = UiStore()
        let refused = try #require(DisplayError(Self.refusal)).line
        try await withTypedTitle("Refused title", in: session, of: release) {
            session.save(presence: ScreenPresence(), uiStore: uiStore) { _ in
                Issue.record("The save ran without the typed title")
            }
            try await Wait.until { asked.value }
            session.cancelTasks()
            answered.yield()
            try await Wait.until { !uiStore.alert.errors.isEmpty }

            #expect(saves.value == 0)
            #expect(
                uiStore.alert.errors.map(\.error.line)
                    == ["Save failed: \(refused)"]
            )
        }
    }
}
