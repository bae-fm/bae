import AppKit
import BaeKit
import BaeKitServices
import Observation
import SwiftUI
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

@MainActor
@Observable
private final class MetadataSourceRecorder {
    var fileTagApplications: [Data] = []
    var clearError: (any Error)?
    var events: [String] = []
    var clearedKeys: [Data] = []
    var identifiedKeys: [Data] = []
    var automaticKeys: [Data] = []
    var errors: [DisplayError] = []
    /// Whether core stored the text of the field a command finishes first.
    var fieldAnswer = CommitAnswer.stored
    var trackEditsAsked = 0
    var trackEditsStored = 0
    /// Ends the wait of a track's write, as core's answer does.
    let trackEditAnswer = AsyncStream.makeStream(of: Void.self)

    var importer: Importer {
        Importer(
            applyCandidateFileMetadata: { [self] key in
                await MainActor.run {
                    fileTagApplications.append(key)
                    return .done
                }
            },
            clearCandidateMetadata: { [self] key in
                try await MainActor.run {
                    events.append("clear")
                    if let clearError { throw clearError }
                    clearedKeys.append(key)
                }
                return 1
            },
            // Core's re-run is fire-and-forget from any isolation; every
            // press in these tests comes from the main actor, where this
            // recorder lives.
            rerunIdentifyForCandidate: { [self] key in
                MainActor.assumeIsolated { identifiedKeys.append(key) }
            },
            identifyAutomatically: { [self] key in
                await MainActor.run { automaticKeys.append(key) }
            },
            changeCandidateTrack: { [self] _, _, _, _ in
                let answer = await MainActor.run {
                    trackEditsAsked += 1
                    return trackEditAnswer.stream
                }
                for await _ in answer { break }
                await MainActor.run { trackEditsStored += 1 }
            }
        )
    }

    func services(_ store: ImportStore) -> ImportMappingServices {
        ImportMappingServices(
            importer: importer,
            importStore: store,
            endEditing: { [self] _ in
                events.append("end editing")
                let answer = fieldAnswer
                return Task { answer }
            },
            previewAudio: PreviewAudio.stub(),
            openDocument: { _, _, _ in },
            openImages: { _, _ in },
            onError: { [self] in errors.append($0) }
        )
    }
}

@MainActor
@Suite("Import metadata sources")
struct ImportMetadataSourceTests {}

extension ImportMetadataSourceTests {
    @Test("Clear metadata finishes editing then clears the draft")
    func clearFinishesEditingFirst() async throws {
        let store = MappingFixtures.store(mapping: nil)
        let recorder = MetadataSourceRecorder()
        ImportMappingFlow.clearMetadata(
            key: MappingFixtures.candidateKey,
            services: recorder.services(store)
        )
        try await Wait.until { !recorder.clearedKeys.isEmpty }

        #expect(recorder.clearedKeys == [MappingFixtures.candidateKey])
        #expect(recorder.events == ["end editing", "clear"])
        #expect(recorder.fileTagApplications.isEmpty)
        #expect(recorder.errors.isEmpty)
    }

    @Test("Clear metadata sends nothing when the field is not stored")
    func clearingWithAFieldThatIsNotStoredSendsNothing() async throws {
        let recorder = MetadataSourceRecorder()
        recorder.fieldAnswer = .notStored
        let services = recorder.services(MappingFixtures.store(mapping: nil))
        ImportMappingFlow.clearMetadata(
            key: MappingFixtures.candidateKey,
            services: services
        )
        try await Wait.until { recorder.events == ["end editing"] }
        // A second press whose field is stored reaches core after anything
        // the first one sent.
        recorder.fieldAnswer = .stored
        let second = Data("second".utf8)
        ImportMappingFlow.clearMetadata(key: second, services: services)
        try await Wait.until { !recorder.clearedKeys.isEmpty }

        #expect(recorder.clearedKeys == [second])
        #expect(recorder.errors.isEmpty)
    }

    @Test("A track's edit answers once core stored the track")
    func aTrackEditAnswersOnceCoreStoredIt() async throws {
        let store = MappingFixtures.store(
            mapping: MappingFixtures.thirteenFileTable
        )
        let recorder = MetadataSourceRecorder()
        let actions = ImportMappingFlow.actions(
            key: MappingFixtures.candidateKey,
            services: recorder.services(store)
        )
        let track = try #require(
            MappingFixtures.mapping(of: store)?.trackRows.first?.track
        )

        let edit = Task {
            let answer = await actions.editTrack(
                track,
                .title(title: "Edited")
            )
            #expect(answer == .stored)
            return recorder.trackEditsStored
        }
        try await Wait.until { recorder.trackEditsAsked == 1 }
        recorder.trackEditAnswer.continuation.yield()

        #expect(await edit.value == 1)
    }

    @Test("Clear metadata failures reach the existing error presentation")
    func clearReportsFailure() async throws {
        let recorder = MetadataSourceRecorder()
        recorder.clearError = NSError(
            domain: "ClearTest",
            code: 1,
            userInfo: [NSLocalizedDescriptionKey: "Source changed"]
        )
        ImportMappingFlow.clearMetadata(
            key: MappingFixtures.candidateKey,
            services: recorder.services(MappingFixtures.store(mapping: nil))
        )
        try await Wait.until { !recorder.errors.isEmpty }

        #expect(
            recorder.errors.map(\.line) == [
                "Could not save that change: Source changed"
            ]
        )
        #expect(recorder.fileTagApplications.isEmpty)
    }
}

extension ImportMetadataSourceTests {
    /// Choosing a surface is the pane's own state: the store moves the pane
    /// at once, writes nothing, and a later read leaves it where it went.
    @Test("moving the pane keeps it where it went across reads")
    func choosingASurfaceStaysInThePane() throws {
        let store = MappingFixtures.store(
            mapping: nil,
            metadataProvenance: nil,
            releaseLink: nil,
            edit: MappingFixtures.blankEdit,
        )

        store.movePane(.findOnline, forKey: MappingFixtures.candidateKey)
        #expect(
            store.candidate(forKey: MappingFixtures.candidateKey)?
                .metadataPresentation == .findOnline
        )

        // A later read of the folder shown reaches the store as its head.
        store.applyCandidateHead(
            key: MappingFixtures.candidateKey,
            head:
                MappingFixtures.reads(
                    mapping: nil,
                    edit: MappingFixtures.blankEdit,
                    metadataProvenance: nil,
                    releaseLink: nil,
                    presentation: .draft
                )
                .head
        )

        #expect(
            store.candidate(forKey: MappingFixtures.candidateKey)?
                .metadataPresentation == .findOnline
        )
    }

    /// Resetting to tags is one command: it replaces the draft with what the
    /// candidate's own files say and leaves the pane on the draft it wrote.
    /// There is no surface to review the tags on first.
    @Test(
        "resetting to file metadata applies the folder's own metadata to the draft"
    )
    func resetToFileMetadataAppliesTheFoldersOwnMetadata() async throws {
        let store = MappingFixtures.store(
            mapping: MappingFixtures.thirteenFileTable
        )
        let recorder = MetadataSourceRecorder()

        ImportMappingFlow.resetToFileMetadata(
            key: MappingFixtures.candidateKey,
            services: recorder.services(store)
        )
        try await Wait.until {
            recorder.fileTagApplications == [MappingFixtures.candidateKey]
        }

        #expect(recorder.fileTagApplications == [MappingFixtures.candidateKey])
        #expect(recorder.errors.isEmpty)
    }

    /// Automatic opens identification's results and asks core, which decides
    /// what it takes: the stored verdict shown as it stood, or a run started.
    /// The store asks for no run itself.
    @Test("Automatic opens the results and asks core every time")
    func automaticAsksCore() async throws {
        let store = MappingFixtures.store(
            mapping: nil,
            metadataProvenance: nil,
            releaseLink: nil,
            edit: MappingFixtures.blankEdit
        )
        let recorder = MetadataSourceRecorder()
        let services = recorder.services(store)
        let candidate = try #require(
            store.candidate(forKey: MappingFixtures.candidateKey)
        )

        ImportMappingFlow.identify(candidate, services: services)
        ImportMappingFlow.identify(candidate, services: services)
        try await Wait.until { recorder.automaticKeys.count == 2 }

        #expect(
            recorder.automaticKeys
                == [MappingFixtures.candidateKey, MappingFixtures.candidateKey]
        )
        #expect(recorder.identifiedKeys.isEmpty)
        #expect(
            store.candidate(forKey: MappingFixtures.candidateKey)?
                .panePosition
                == CandidatePanePosition(
                    presentation: .findOnline,
                    findOnlineSection: .automatic
                )
        )
    }

    @Test("Automatic stays on the draft when the field is not stored")
    func identifyingWithAFieldThatIsNotStoredStaysOnTheDraft() async throws {
        let store = MappingFixtures.store(
            mapping: nil,
            metadataProvenance: nil,
            releaseLink: nil,
            edit: MappingFixtures.blankEdit
        )
        let recorder = MetadataSourceRecorder()
        recorder.fieldAnswer = .notStored
        let services = recorder.services(store)
        let candidate = try #require(
            store.candidate(forKey: MappingFixtures.candidateKey)
        )

        ImportMappingFlow.identify(candidate, services: services)
        try await Wait.until { recorder.events == ["end editing"] }

        #expect(recorder.automaticKeys.isEmpty)
        #expect(
            store.candidate(forKey: MappingFixtures.candidateKey)?
                .metadataPresentation == .draft
        )
        #expect(recorder.errors.isEmpty)
    }

    @Test("clearing metadata dispatches the candidate command")
    func clearMetadataDispatchesCommand() async throws {
        let store = MappingFixtures.store(mapping: nil)
        let recorder = MetadataSourceRecorder()

        ImportMappingFlow.clearMetadata(
            key: MappingFixtures.candidateKey,
            services: recorder.services(store)
        )
        try await Wait.until { !recorder.clearedKeys.isEmpty }

        #expect(recorder.clearedKeys == [MappingFixtures.candidateKey])
        #expect(recorder.errors.isEmpty)
    }
}

@MainActor
@Suite("Import file tags repeatability")
struct ImportFileTagsRepeatabilityTests {
    /// Resetting to tags twice reads the files twice and writes the draft
    /// twice: the command carries no memory of an earlier read, so nothing has
    /// to be cleared between them.
    @Test("the draft can be reset to tags again without clearing metadata")
    func theDraftCanBeResetToTagsAgainWithoutClearingMetadata()
        async throws
    {
        let key = MappingFixtures.candidateKey
        let store = MappingFixtures.store(
            mapping: MappingFixtures.thirteenFileTable
        )
        let recorder = MetadataSourceRecorder()
        let services = recorder.services(store)

        for applications in 1...2 {
            ImportMappingFlow.resetToFileMetadata(key: key, services: services)
            try await Wait.until {
                recorder.fileTagApplications.count == applications
            }
            store.showCandidate(
                key: key,
                reads: MappingFixtures.reads(
                    mapping: MappingFixtures.fileTagsTable,
                    metadataProvenance: .fileMetadata
                )
            )
            #expect(
                store.candidate(forKey: key)?.metadataPresentation == .draft
            )
        }

        #expect(recorder.fileTagApplications == [key, key])
        #expect(
            store.candidate(forKey: key)?.draft.summary?.metadataProvenance
                == .fileMetadata
        )
    }
}

@MainActor
@Suite("Import metadata card layout")
struct ImportMetadataCardLayoutTests {
    @Test(
        "source actions lead the card above cover and fields",
        arguments: [nil, BridgeMetadataProvenance.fileMetadata]
    )
    func sourceActionsLeadTheCardAboveCoverAndFields(
        provenance: BridgeMetadataProvenance?
    ) async throws {
        try await assertCardLayout(provenance: provenance)
    }

    /// A blank draft keeps its title and album year beside the cover and the
    /// pressing's year below it, showing the form's dash and named for its
    /// row. A blank draft holds no label or barcode row: each offers its Add
    /// button instead.
    @Test("identity fields sit beside the cover and release fields under it")
    func identityFieldsSitBesideTheCoverAndReleaseFieldsUnderIt()
        async throws
    {
        let recorder = MetadataCardActionRecorder()
        try await AppHostedWindow.with(
            metadataHeader(
                provenance: nil,
                draftIsBlank: true,
                recorder: recorder
            ),
            in: .mainWindow,
            size: NSSize(width: 900, height: 900)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)

            let fields = SnapshotTestSupport.descendants(of: host)
                .compactMap { $0 as? NSTextField }
                .filter(\.isEditable)
            let cover = try coverFrame(in: host)
            #expect(fields.count == 3)
            for placeholder in [
                String(localized: "Album title"),
                String(localized: "Album year"),
            ] {
                let field = try #require(
                    fields.first {
                        $0.placeholderAttributedString?.string == placeholder
                    }
                )
                #expect(field.accessibilityLabel() == placeholder)
                let frame = field.convert(field.bounds, to: host)
                #expect(frame.minX >= cover.maxX)
                #expect(frame.minY < cover.maxY)
                #expect(frame.maxY > cover.minY)
            }
            // The empty mark is an attributed placeholder: it carries its own
            // colour and the field's plain font.
            let dashed = fields.filter {
                $0.placeholderAttributedString?.string == "\u{2014}"
            }
            #expect(
                Set(dashed.compactMap { $0.accessibilityLabel() }) == [
                    String(localized: "Year")
                ]
            )
            for field in dashed {
                let frame = field.convert(field.bounds, to: host)
                #expect(
                    host.isFlipped
                        ? frame.minY >= cover.maxY : frame.maxY <= cover.minY
                )
            }
        }
    }

    private func assertCardLayout(
        provenance: BridgeMetadataProvenance?
    ) async throws {
        let recorder = MetadataCardActionRecorder()
        let size = NSSize(width: 900, height: 520)
        try await AppHostedWindow.with(
            metadataHeader(
                provenance: provenance,
                draftIsBlank: false,
                recorder: recorder
            ),
            in: .mainWindow,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let (identify, search) = try releaseEntryFrames(in: host)
            let menu = try menuFrame(in: host)
            let cover = try coverFrame(in: host)

            // The card's actions have its first row to themselves: none shares a
            // band with the cover, and they read left to right — the entry that
            // asks for a run, the entry that asks for nothing, then the menu of
            // what rewrites the draft.
            #expect(!identify.intersects(cover))
            #expect(!search.intersects(cover))
            #expect(!menu.intersects(cover))
            #expect(identify.maxY <= cover.minY || identify.minY >= cover.maxY)
            #expect(identify.maxX < search.minX)
            #expect(search.maxX < menu.minX)
            try HostedInput.click(at: identify.center, in: host)
            #expect(recorder.identifyCount == 1)
            #expect(recorder.searchCount == 0)
            try HostedInput.click(at: search.center, in: host)
            #expect(recorder.identifyCount == 1)
            #expect(recorder.searchCount == 1)
        }
    }

    private func metadataHeader(
        provenance: BridgeMetadataProvenance?,
        draftIsBlank: Bool,
        recorder: MetadataCardActionRecorder
    ) -> some View {
        let editValues =
            draftIsBlank
            ? MappingFixtures.blankEdit : PreviewData.confirmEditValues
        let candidate = Candidate(
            reads: MappingFixtures.reads(
                mapping: MappingFixtures.thirteenFileTable,
                edit: editValues,
                metadataProvenance: provenance
            )
        )
        return MacReleaseEditor(
            actionRow: .importing(nil),
            commands: commands(recording: recorder),
            card: ReleaseEditorCard(
                values: { editValues },
                pressingOffers: { PreviewData.pressingOffers },
                albumPeople: { nil },
                writer: ReleaseFieldWriter.withoutForm(),
                cover: ReleaseCover(
                    content: { nil },
                    onEdit: nil,
                    drop: ReleaseCoverDrop(
                        enabled: .value(true),
                        send: { _ in },
                        failed: { _ in }
                    )
                ),
                sourceAudio: { candidate.draft.summary?.sourceAudio },
                album: { nil },
                albumActions: DraftAlbumActions(
                    pick: { _ in },
                    search: { _ in .fixed([]) }
                )
            ),
            catalogs: .value(
                ReleaseEditorCatalogs(
                    records: nil,
                    discogsPage: nil,
                    link: nil
                )
            ),
            tracks: ReleaseEditorTracks(
                images: { nil },
                sides: { nil },
                files: { nil },
                actions: inertMappingActions().trackTable
            ),
            editingCommands: EditingCommitCommands(),
            editable: .value(true),
            searching: false,
            search: { EmptyView() }
        )
        .frame(width: 900, height: 520)
    }

    private func commands(
        recording recorder: MetadataCardActionRecorder
    ) -> ReleaseEditorCommands {
        ReleaseEditorCommands(
            identifyAutomatically: { recorder.identifyCount += 1 },
            search: { recorder.searchCount += 1 },
            metadataCommand: { command in
                self.runCommand(command, recording: recorder)
            },
            unlink: {},
            identifyEnabled: .value(true)
        )
    }

    private func runCommand(
        _ command: ReleaseMetadataCommand,
        recording recorder: MetadataCardActionRecorder
    ) {
        command.run(
            resetToFileMetadata: { recorder.tagsCount += 1 },
            clearMetadata: { recorder.clearCount += 1 }
        )
    }

    /// The two buttons the card puts in the key-view loop, in reading order:
    /// the two ways to a release. Everything that rewrites the draft is in the
    /// menu beside them.
    private func releaseEntryFrames(
        in host: NSView
    ) throws -> (identify: NSRect, search: NSRect) {
        let menus = try HostedMenus.controls(in: host)
        let controls = focusFrames(in: host)
            // The bar's buttons are of the regular control height; the icon
            // buttons beside the pressing rows are smaller.
            .filter { frame in
                frame.height >= 24
                    && !menus.contains {
                        $0.insetBy(dx: -2, dy: -2).contains(frame)
                    }
            }
            .sorted { $0.minX < $1.minX }
        #expect(controls.count == 2)
        return (try #require(controls.first), try #require(controls.last))
    }

    /// The frame of the card's own menu, the one the two draft commands live
    /// behind, told apart from the release grid's fact menus by where it
    /// sits: in the action row, level with the identify buttons.
    private func menuFrame(in host: NSView) throws -> NSRect {
        let (_, search) = try releaseEntryFrames(in: host)
        let menus = try HostedMenus.controls(in: host)
            .filter { $0.minY < search.maxY && $0.maxY > search.minY }
        #expect(menus.count == 1)
        return try #require(menus.first)
    }

    private func focusFrames(in host: NSView) -> [NSRect] {
        focusViews(in: host)
            .map { $0.convert($0.bounds, to: host) }
    }

    private func coverFrame(in host: NSView) throws -> NSRect {
        let side = ReleaseCoverWell.coverSize
        let frames = SnapshotTestSupport.descendants(of: host)
            .filter { $0.bounds.width == side && $0.bounds.height == side }
            .map { $0.convert($0.bounds, to: host) }
        let frame = try #require(frames.first)
        #expect(frames.allSatisfy { $0 == frame })
        return frame
    }

    private func focusViews(in host: NSView) -> [NSView] {
        host.subviews.filter {
            $0.nextKeyView != nil || $0.previousKeyView != nil
        }
    }
}

extension ImportMetadataCardLayoutTests {
    /// The metadata menu lists every draft command, and each confirmed
    /// command runs its own action and no other.
    @Test("each draft command runs only its own action")
    func eachDraftCommandRunsOnlyItsOwnAction() {
        #expect(
            ReleaseMetadataCommand.allCases.map(\.title) == [
                "Reset to file metadata", "Clear metadata",
            ]
        )
        // Each command's runs of reset to tags, and clear.
        let runs: [ReleaseMetadataCommand: [Int]] = [
            .resetToFileMetadata: [1, 0],
            .clearMetadata: [0, 1],
        ]
        for command in ReleaseMetadataCommand.allCases {
            let recorder = MetadataCardActionRecorder()
            runCommand(command, recording: recorder)
            #expect(
                [recorder.tagsCount, recorder.clearCount] == runs[command],
                "\(command)"
            )
            #expect(recorder.identifyCount == 0)
            #expect(recorder.searchCount == 0)
        }
    }

    @Test("source audio summary has no disclosure control")
    func sourceAudioSummaryHasNoDisclosureControl() async throws {
        let sourceAudio = try #require(
            PreviewData.mappingCandidate.draft.summary?.sourceAudio
        )
        let size = NSSize(width: 240, height: 40)
        try await AppHostedWindow.with(
            SourceAudioLine(sourceAudio: sourceAudio)
                .frame(width: size.width, height: size.height),
            in: .mainWindow,
            size: size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)

            #expect(focusFrames(in: host).isEmpty)
        }
    }

    /// A draft already read from a release keeps both ways back to Find
    /// online: identifying again is how a person disagrees with the match,
    /// and searching by name is how they go looking for a different one.
    @Test("matched release keeps the card actions")
    func matchedReleaseKeepsTheCardActions() async throws {
        let recorder = MetadataCardActionRecorder()
        try await AppHostedWindow.with(
            metadataHeader(
                provenance: .externalRelease(
                    record: BridgeLookupRef(
                        catalog: .musicBrainz,
                        key: "release-mb"
                    )
                ),
                draftIsBlank: false,
                recorder: recorder
            ),
            in: .mainWindow,
            size: NSSize(width: 900, height: 520)
        ) { _, host in
            try await SnapshotTestSupport.settle(host)

            #expect(throws: Never.self) { try releaseEntryFrames(in: host) }
            #expect(throws: Never.self) { try menuFrame(in: host) }
        }
    }

    @Test("source audio facts break only between components")
    func sourceAudioFactsBreakOnlyBetweenComponents() {
        let summary = BridgeSourceAudioSummary.uniform(
            descriptor: BridgeSourceAudioDescriptor(
                layout: .cue,
                format: MappingFixtures.audioFormat
            )
        )

        #expect(
            summary.text == "FLAC · 44.1\u{00a0}kHz · 16\u{2011}bit · Stereo"
        )
    }
}

@MainActor
@Observable
private final class MetadataCardActionRecorder {
    var identifyCount = 0
    var searchCount = 0
    var tagsCount = 0
    var clearCount = 0
}

extension NSRect {
    fileprivate var center: NSPoint {
        NSPoint(x: midX, y: midY)
    }
}

/// Every presentation write the store made, so a test can read what it would
/// have stored with the candidate.
