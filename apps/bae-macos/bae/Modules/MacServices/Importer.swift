import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Foundation
import os.log

private let importerLogger = Logger.bae("Importer")

/// Import-flow operations: watched-folder management, scan, identify,
/// candidate search, signal dismissal, file-tag shot, and commit.
public final class Importer: Sendable, Observable {
    private let operations: ImportOperations
    /// The cover saves, one candidate's one at a time.
    private let coverWrites = KeyedSerialCommands<Data>()
    /// The writes of drafts that the pane's fields, rows, commands and picks
    /// ask for, one candidate's one at a time, so that core takes them in the
    /// order the person made them.
    public let draftWrites = KeyedSerialCommands<Data>()
    /// The fake library's counter for the reads this importer opens.
    public let unanswered: UnansweredCount?

    public init(
        counting unanswered: UnansweredCount? = nil,
        candidateSourceFolders:
            @escaping @Sendable (Data) async throws -> [Data] = { _ in
                throw StubError.notImplemented
            },
        combineFolder:
            @escaping @Sendable (BridgeFolderReleaseDecisionKey) async throws
            -> Data = { _ in throw StubError.notImplemented },
        separateCandidate: @escaping @Sendable (Data) async throws -> Void =
            { _ in throw StubError.notImplemented },
        addWatchedFolder: @escaping @Sendable (Data) async throws -> Void = {
            _ in
        },
        removeWatchedFolder: @escaping @Sendable (Data) async throws -> Void =
            {
                _ in
            },
        refreshWatchedFolder:
            @escaping @Sendable (Data) async throws -> Void = { _ in },
        setSheetBinding:
            @escaping @Sendable (Data, String, String, String?) async throws
            -> Void =
            { _, _, _, _ in },
        applyCandidateExternalMetadata:
            @escaping @Sendable (Data, BridgePressingLink, BridgeCatalogApply?)
            async throws -> BridgePaneOutcome = { _, _, _ in
                throw StubError.notImplemented
            },
        catalogApply: @escaping @Sendable () -> (any CatalogApplySource)? = {
            nil
        },
        applyCandidateFileMetadata:
            @escaping @Sendable (Data) async throws -> BridgePaneOutcome = {
                _ in throw StubError.notImplemented
            },
        keepCandidateDraft:
            @escaping @Sendable (Data) async throws -> BridgePaneOutcome = {
                _ in throw StubError.notImplemented
            },
        linkCandidateSharedAlbum:
            @escaping @Sendable (Data) async throws -> BridgePaneOutcome = {
                _ in throw StubError.notImplemented
            },
        unlinkCandidateRelease:
            @escaping @Sendable (Data) async throws -> BridgePaneOutcome = {
                _ in throw StubError.notImplemented
            },
        clearCandidateMetadata:
            @escaping @Sendable (Data) async throws -> UInt64 = { _ in
                throw StubError.notImplemented
            },
        setSheetPlace:
            @escaping @Sendable (Data, String, BridgeSheetPlace) async throws
            -> Void = { _, _, _ in },
        autoIdentifyRelease:
            @escaping @Sendable (String) async throws -> Void = { _ in },
        editReleaseLookupChoices:
            @escaping @Sendable (String, BridgeLookupChoiceEdit) async throws
            -> Void = { _, _ in },
        endReleaseIdentification:
            @escaping @Sendable (String) async throws -> Void = { _ in },
        startCandidateSearch:
            @escaping @Sendable (Data, BridgeSearchQuery) async throws ->
            Void = { _, _ in },
        retryCandidateSearch:
            @escaping @Sendable (Data) async throws -> Void = { _ in },
        subscribeCandidateRuntime:
            @escaping @Sendable (Data) -> CandidateRuntimeSubscription? = {
                _ in nil
            },
        subscribeCandidateCards:
            @escaping @Sendable (Data) -> CandidateCardsSubscription? = {
                _ in nil
            },
        subscribeCandidateSearchHead:
            @escaping @Sendable (Data) -> CandidateSearchHeadSubscription? = {
                _ in nil
            },
        subscribeCandidateSearchSources:
            @escaping @Sendable (Data) -> CandidateSearchSourcesSubscription? =
            {
                _ in nil
            },
        subscribeCandidateSearchCards:
            @escaping @Sendable (Data) -> CandidateSearchCardsSubscription? = {
                _ in nil
            },
        folderImages: @escaping @Sendable () -> FolderImagesQuery? = { nil },
        coverGallery:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeCoverGallery, GalleryRequest<Data>
            > =
            {
                fatalError("The importer's cover gallery is not installed")
            },
        sheetLineChoices:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeSheetLineOptions, BridgeSheetLineId
            > =
            {
                fatalError(
                    "The importer's sheet line choices are not installed"
                )
            },
        editCandidateLookupChoices:
            @escaping @Sendable (Data, BridgeLookupChoiceEdit) async throws ->
            BridgePaneOutcome = { _, _ in .done },
        rerunIdentifyForCandidate:
            @escaping @Sendable (Data) -> Void = { _ in },
        cancelAllIdentification:
            @escaping @Sendable () async throws -> Void = {},
        cancelCandidateIdentification:
            @escaping @Sendable (Data) async throws -> Void = { _ in },
        cancelAllImports: @escaping @Sendable () -> Void = {},
        identifyAutomatically:
            @escaping @Sendable (Data) async throws -> Void = { _ in },
        retryCandidateCover:
            @escaping @Sendable (Data) async throws -> BridgePaneOutcome = {
                _ in .done
            },
        setCandidateCover:
            @escaping @Sendable (Data, BridgeCoverSelection) async throws ->
            Void = { _, _ in },
        setCandidateEditField:
            @escaping @Sendable (Data, BridgeCandidateEditField, String)
            async throws -> Void = { _, _, _ in },
        changeCandidateLabels:
            @escaping @Sendable (Data, [BridgeLabelChange]) async throws
            -> Void = { _, _ in },
        changeCandidateBarcodes:
            @escaping @Sendable (Data, [BridgeBarcodeChange]) async throws
            -> Void = { _, _ in },
        setCandidateAlbum:
            @escaping @Sendable (Data, BridgeAlbumPick) async throws
            -> Void = { _, _ in },
        readCandidateDocument:
            @escaping @Sendable (Data, String) async throws -> String = {
                _,
                _ in throw StubError.notImplemented
            },
        setCandidatePressingFact:
            @escaping @Sendable (Data, BridgePressingFactEdit) async throws
            -> Void = { _, _ in },
        editCandidateAlbumPeople:
            @escaping @Sendable (Data, BridgeCreditsEdit) async throws
            -> Void = { _, _ in },
        changeCandidateTrack:
            @escaping @Sendable (
                Data, String, BridgeAudioFile?, BridgeTrackChange
            ) async throws -> Void = { _, _, _, _ in },
        startImport:
            @escaping @Sendable (Data) async throws -> BridgePaneOutcome = {
                _ in .done
            },
        setIdentifyAutomatically:
            @escaping @MainActor @Sendable (Bool) async throws -> Void = { _ in
            },
        setMetadataSourceEnabled:
            @escaping @MainActor @Sendable (
                BridgeLookupCatalog, BridgeCatalogService, Bool
            ) async throws -> Void = { _, _, _ in },
        setMetadataSourceFirst:
            @escaping @MainActor @Sendable (
                BridgeLookupCatalog, BridgeCatalogService
            ) async throws -> Void = { _, _ in },
        setImportWhenIdentified:
            @escaping @MainActor @Sendable (Bool) async throws -> Void = { _ in
            },
        setImportDestination:
            @escaping @MainActor @Sendable (BridgeImportDestination)
            async throws -> Void = { _ in }
    ) {
        self.unanswered = unanswered
        operations = ImportOperations(
            candidateSourceFolders: candidateSourceFolders,
            combineFolder: combineFolder,
            separateCandidate: separateCandidate,
            addWatchedFolder: addWatchedFolder,
            removeWatchedFolder: removeWatchedFolder,
            refreshWatchedFolder: refreshWatchedFolder,
            setSheetBinding: setSheetBinding,
            applyCandidateExternalMetadata: applyCandidateExternalMetadata,
            catalogApply: catalogApply,
            applyCandidateFileMetadata: applyCandidateFileMetadata,
            keepCandidateDraft: keepCandidateDraft,
            linkCandidateSharedAlbum: linkCandidateSharedAlbum,
            unlinkCandidateRelease: unlinkCandidateRelease,
            clearCandidateMetadata: clearCandidateMetadata,
            setSheetPlace: setSheetPlace,
            autoIdentifyRelease: autoIdentifyRelease,
            editReleaseLookupChoices: editReleaseLookupChoices,
            endReleaseIdentification: endReleaseIdentification,
            startCandidateSearch: startCandidateSearch,
            retryCandidateSearch: retryCandidateSearch,
            subscribeCandidateRuntime: subscribeCandidateRuntime,
            subscribeCandidateCards: subscribeCandidateCards,
            subscribeCandidateSearchHead: subscribeCandidateSearchHead,
            subscribeCandidateSearchSources: subscribeCandidateSearchSources,
            subscribeCandidateSearchCards: subscribeCandidateSearchCards,
            folderImages: folderImages,
            coverGallery: coverGallery,
            sheetLineChoices: sheetLineChoices,
            editCandidateLookupChoices: editCandidateLookupChoices,
            rerunIdentifyForCandidate: rerunIdentifyForCandidate,
            cancelAllIdentification: cancelAllIdentification,
            cancelCandidateIdentification: cancelCandidateIdentification,
            cancelAllImports: cancelAllImports,
            identifyAutomatically: identifyAutomatically,
            retryCandidateCover: retryCandidateCover,
            setCandidateCover: setCandidateCover,
            setCandidateEditField: setCandidateEditField,
            changeCandidateLabels: changeCandidateLabels,
            changeCandidateBarcodes: changeCandidateBarcodes,
            setCandidateAlbum: setCandidateAlbum,
            readCandidateDocument: readCandidateDocument,
            setCandidatePressingFact: setCandidatePressingFact,
            editCandidateAlbumPeople: editCandidateAlbumPeople,
            changeCandidateTrack: changeCandidateTrack,
            startImport: startImport,
            setIdentifyAutomatically: setIdentifyAutomatically,
            setMetadataSourceEnabled: setMetadataSourceEnabled,
            setMetadataSourceFirst: setMetadataSourceFirst,
            setImportWhenIdentified: setImportWhenIdentified,
            setImportDestination: setImportDestination
        )
    }

    private init(operations: ImportOperations, unanswered: UnansweredCount?) {
        self.operations = operations
        self.unanswered = unanswered
    }
}

extension Importer {
    public func candidateSourceFolders(_ key: Data) async throws -> [Data] {
        try await operations.candidateSourceFolders(key)
    }

    public func combineFolder(
        _ key: BridgeFolderReleaseDecisionKey
    ) async throws -> Data {
        try await operations.combineFolder(key)
    }

    public func separateCandidate(_ key: Data) async throws {
        try await operations.separateCandidate(key)
    }

    /// Take in the folder at `path`: watch it, or read again the watched
    /// folder that covers it.
    func addWatchedFolder(_ path: Data) async throws {
        try await operations.addWatchedFolder(path)
    }

    public func removeWatchedFolder(_ path: Data) async throws {
        try await operations.removeWatchedFolder(path)
    }

    public func refreshWatchedFolder(_ path: Data) async throws {
        try await operations.refreshWatchedFolder(path)
    }

    public func setSheetBinding(
        _ candidateKey: Data,
        _ sheetFileId: String,
        _ fileReference: String,
        _ audioFileId: String?
    ) async throws {
        try await operations.setSheetBinding(
            candidateKey,
            sheetFileId,
            fileReference,
            audioFileId
        )
    }

    /// Link the candidate to the release a pick names, claiming every source
    /// that pick carried, and read its draft from it, each network read it
    /// waits on written to `apply`'s stream.
    public func applyCandidateExternalMetadata(
        _ candidateKey: Data,
        link: BridgePressingLink,
        apply: BridgeCatalogApply?
    ) async throws -> BridgePaneOutcome {
        try await operations.applyCandidateExternalMetadata(
            candidateKey,
            link,
            apply
        )
    }

    /// A new apply of a catalog release, for the row that shows what it
    /// waits on; `nil` where no bridge is behind the importer.
    public func catalogApply() -> (any CatalogApplySource)? {
        operations.catalogApply()
    }

    /// Read the candidate's files' own tags into its draft, a pane command:
    /// its failure is stated on the pane.
    public func applyCandidateFileMetadata(_ candidateKey: Data) async throws
        -> BridgePaneOutcome
    {
        try await operations.applyCandidateFileMetadata(candidateKey)
    }

    /// Keep the candidate's own draft over what its lookup offered, a pane
    /// command that goes back to the draft; its failure is stated on the pane.
    public func keepCandidateDraft(_ candidateKey: Data) async throws
        -> BridgePaneOutcome
    {
        try await operations.keepCandidateDraft(candidateKey)
    }

    /// Link the candidate to the album the pressings its lookup offers are
    /// of, its pressing unknown, taking what they agree on into its draft — a
    /// pane command that goes back to the draft; its failure is stated on the
    /// pane.
    public func linkCandidateSharedAlbum(_ candidateKey: Data) async throws
        -> BridgePaneOutcome
    {
        try await operations.linkCandidateSharedAlbum(candidateKey)
    }

    /// Unlink the candidate from its release, a pane command whose failure is
    /// stated on the pane. The draft stays as it is.
    public func unlinkCandidateRelease(_ candidateKey: Data) async throws
        -> BridgePaneOutcome
    {
        try await operations.unlinkCandidateRelease(candidateKey)
    }

    public func clearCandidateMetadata(_ candidateKey: Data) async throws
        -> UInt64
    {
        try await operations.clearCandidateMetadata(candidateKey)
    }

    public func setSheetPlace(
        _ candidateKey: Data,
        _ sheetFileId: String,
        _ place: BridgeSheetPlace
    ) async throws {
        try await operations.setSheetPlace(candidateKey, sheetFileId, place)
    }

    /// Re-identify a library release, asking about what core holds for this
    /// session.
    public func autoIdentifyRelease(_ releaseId: String) async throws {
        try await operations.autoIdentifyRelease(releaseId)
    }

    /// Make one change to what a library release's session asks about; core
    /// identifies it again from the changed choices.
    public func editReleaseLookupChoices(
        _ releaseId: String,
        _ edit: BridgeLookupChoiceEdit
    ) async throws {
        try await operations.editReleaseLookupChoices(releaseId, edit)
    }

    /// End a library release's re-identify session: its identification stops
    /// and core forgets what it asked about.
    public func endReleaseIdentification(_ releaseId: String) async throws {
        try await operations.endReleaseIdentification(releaseId)
    }

    /// Submit a candidate's typed search: every configured provider is asked
    /// at once and each answer lands on the candidate's runtime, which the
    /// pane already watches. Clears the failure the pane states.
    public func startCandidateSearch(
        _ candidateKey: Data,
        _ query: BridgeSearchQuery
    ) async throws {
        try await operations.startCandidateSearch(candidateKey, query)
    }

    /// Re-ask only the providers whose part of the search failed.
    public func retryCandidateSearch(_ candidateKey: Data) async throws {
        try await operations.retryCandidateSearch(candidateKey)
    }

    /// Open one live read of the images a candidate folder's lightbox shows;
    /// `nil` where no bridge is behind the importer.
    public func folderImages() -> FolderImagesQuery? {
        operations.folderImages()
    }

    /// Open the live read of a candidate's cover picker, which shows nothing
    /// until a request names the candidate.
    public func coverGallery() -> KeyedDetailQuery<
        BridgeCoverGallery, GalleryRequest<Data>
    > {
        operations.coverGallery()
    }

    /// Open the live read of the audio files a FILE line of a CUE sheet can
    /// play from, which shows nothing until it is set to a line.
    public func sheetLineChoices() -> KeyedDetailQuery<
        BridgeSheetLineOptions, BridgeSheetLineId
    > {
        operations.sheetLineChoices()
    }

    /// Make one change to what a candidate's identification asks about; core
    /// applies it to the choices it holds and starts the run that reads them.
    public func editCandidateLookupChoices(
        _ candidateKey: Data,
        _ edit: BridgeLookupChoiceEdit
    ) async throws -> BridgePaneOutcome {
        try await operations.editCandidateLookupChoices(candidateKey, edit)
    }

    /// Identify a folder candidate again, over what the candidate says its
    /// lookup asks about and the sources the library asks now. Whatever is
    /// running for it is superseded, and any stored answer is replaced.
    ///
    /// Re-asking the providers that failed is this same command: every lookup
    /// goes out again, and core's response cache answers the ones that had
    /// already succeeded.
    public func rerunIdentifyForCandidate(_ candidateKey: Data) {
        operations.rerunIdentifyForCandidate(candidateKey)
    }

    /// Take every candidate off the identification queue.
    public func cancelAllIdentification() async throws {
        try await operations.cancelAllIdentification()
    }

    /// Stop identifying one candidate — take it off the identification
    /// queue, ending its run if one started — storing nothing, and put its
    /// pane back on the draft.
    public func cancelCandidateIdentification(_ candidateKey: Data) async throws
    {
        try await operations.cancelCandidateIdentification(candidateKey)
    }

    /// Cancel every import that has not begun writing its release.
    public func cancelAllImports() {
        operations.cancelAllImports()
    }

    /// Show identification's results: the stored verdict as it stood when
    /// there is one, a run started when there is none.
    public func identifyAutomatically(_ candidateKey: Data) async throws {
        try await operations.identifyAutomatically(candidateKey)
    }

    /// Fetch again the cover of the candidate's pick, whose fetch failed — a
    /// pane command whose failure is stated on the pane. The verdict, the
    /// link and the draft stay as they are.
    public func retryCandidateCover(_ candidateKey: Data) async throws
        -> BridgePaneOutcome
    {
        try await operations.retryCandidateCover(candidateKey)
    }

    /// Record the cover this candidate commits with. A save can download the
    /// picture from its catalog while another is asked for, so one candidate's
    /// saves reach core one at a time, in the order the person made them. Each
    /// also reaches core after the draft writes asked for before it, those
    /// core refused included: a cover depends on none of them.
    @MainActor
    public func setCandidateCover(
        _ candidateKey: Data,
        _ cover: BridgeCoverSelection
    ) async throws {
        let write = operations.setCandidateCover
        // Taken at this call: a draft write asked for later can wait for this
        // cover, which therefore must not wait for that write.
        let drafts = draftWrites.earlierEnded(
            of: [candidateKey],
            counting: unanswered
        )
        try await coverWrites[candidateKey]
            .perform(counting: unanswered) {
                await drafts.value
                try await write(candidateKey, cover)
            }
    }

    /// Run `write` as the next draft write of `candidateKey`, once core
    /// stored the pane's field edits. `endEditing` sends those at this call,
    /// and `write` takes its turn then: behind their writes, and ahead of each
    /// write asked for later. It also waits for the covers asked for before
    /// this call. Answers what core answered `write`, or nil when core refused
    /// the text, an earlier write or one of those covers, and `write` did not
    /// run. A cancel of the caller keeps a `write` that has not started from
    /// running. One that has started goes on: core finishes a write it has
    /// begun, so the next write waits until this one ends.
    @MainActor
    public func writeDraft(
        _ candidateKey: Data,
        after endEditing:
            @MainActor (Data) async -> Task<CommitAnswer, Never>,
        _ write:
            @escaping @MainActor () async throws -> BridgePaneOutcome
    ) async throws -> BridgePaneOutcome? {
        let covers = coversAnswered(for: [candidateKey])
        let stored = await endEditing(candidateKey)
        let writes = draftWrites[candidateKey]
        let unanswered = unanswered
        // Asked in a task of its own, which runs after those of the fields'
        // writes and of `stored`, made above, so that its turn comes after
        // theirs. Its closure names the main actor: otherwise Swift promises
        // no order for the starts of two tasks.
        let turn = Task { @MainActor in
            try await writes.perform(
                counting: unanswered,
                refusal: BridgePaneOutcome?.some(.failed)
            ) { () -> BridgePaneOutcome? in
                guard await stored.value == .stored else {
                    importerLogger.warning(
                        "core refused the text or an earlier write of \(bridgeCandidateKeyText(candidateKey: candidateKey)), so the write after it is not sent"
                    )
                    return nil
                }
                guard await covers.value.isEmpty else {
                    importerLogger.warning(
                        "core refused an earlier cover of \(bridgeCandidateKeyText(candidateKey: candidateKey)), so the write after it is not sent"
                    )
                    return nil
                }
                try Task.checkCancellation()
                // In a task of its own: a cancel would drop the call to core
                // while core goes on with the write.
                return try await Task { try await write() }.value
            }
        }
        return try await turn.valueCancellingWithCaller()
    }

    /// A task that ends once core has answered the covers of `candidateKeys`
    /// asked for before this call, and answers the folders of which core
    /// refused one of those after this call. What replaces a folder's draft
    /// replaces its cover too, so it reaches core after them.
    @MainActor
    public func coversAnswered(
        for candidateKeys: Set<Data>
    ) -> Task<Set<Data>, Never> {
        coverWrites.newFailures(of: candidateKeys, counting: unanswered)
    }

    /// How many changes to the drafts and covers of `candidateKeys` core has
    /// refused.
    @MainActor
    public func refusedChanges(to candidateKeys: Set<Data>) -> Int {
        draftWrites.failures(of: candidateKeys)
            + coverWrites.failures(of: candidateKeys)
    }

    /// The tasks of the changes to the draft of `candidateKey`, each recorded
    /// in its draft writes from the press.
    @MainActor
    public func draftChangeTasks(of candidateKey: Data) -> ChangeTasks {
        let writes = draftWrites
        return ChangeTasks { writes.press(over: [candidateKey]) }
    }

    /// The tasks of the changes to the cover of `candidateKey`, each recorded
    /// in its cover writes from the press.
    @MainActor
    public func coverChangeTasks(of candidateKey: Data) -> ChangeTasks {
        let writes = coverWrites
        return ChangeTasks { writes.press(over: [candidateKey]) }
    }

    /// Returns once no change to a draft or a cover of `candidateKeys` is left
    /// that has not ended, each counted from the person's press, those made
    /// while this waits included, or once the calling task is cancelled.
    @MainActor
    public func changesAnswered(for candidateKeys: Set<Data>) async {
        repeat {
            await draftWrites.allEnded(of: candidateKeys)
            await coverWrites.allEnded(of: candidateKeys)
        }
        while (draftWrites.hasUnended(of: candidateKeys)
            || coverWrites.hasUnended(of: candidateKeys)) && !Task.isCancelled
    }

    /// Record one album-level metadata field as the user left it.
    public func setCandidateEditField(
        _ candidateKey: Data,
        _ field: BridgeCandidateEditField,
        _ value: String
    ) async throws {
        try await operations.setCandidateEditField(candidateKey, field, value)
    }

    /// Make `changes` to this candidate's label rows.
    public func changeCandidateLabels(
        _ candidateKey: Data,
        _ changes: [BridgeLabelChange]
    ) async throws {
        try await operations.changeCandidateLabels(candidateKey, changes)
    }

    /// Record what the person picked for the album this candidate files
    /// under: a library album, a new album, or the album its release names.
    public func setCandidateAlbum(
        _ candidateKey: Data,
        _ pick: BridgeAlbumPick
    ) async throws {
        try await operations.setCandidateAlbum(candidateKey, pick)
    }

    /// The text of the candidate's document `fileId`, decoded by core.
    public func readCandidateDocument(
        _ candidateKey: Data,
        _ fileId: String
    ) async throws -> String {
        try await operations.readCandidateDocument(candidateKey, fileId)
    }

    /// Make `changes` to this candidate's barcode rows.
    public func changeCandidateBarcodes(
        _ candidateKey: Data,
        _ changes: [BridgeBarcodeChange]
    ) async throws {
        try await operations.changeCandidateBarcodes(candidateKey, changes)
    }

    /// Record one choice of what this candidate's pressing is.
    public func setCandidatePressingFact(
        _ candidateKey: Data,
        _ fact: BridgePressingFactEdit
    ) async throws {
        try await operations.setCandidatePressingFact(candidateKey, fact)
    }

    /// Make `edit` to the ordered album artists this candidate commits with.
    public func editCandidateAlbumPeople(
        _ candidateKey: Data,
        _ edit: BridgeCreditsEdit
    ) async throws {
        try await operations.editCandidateAlbumPeople(candidateKey, edit)
    }

    /// Make `change` to the mapping-table row `trackId`, which played `file`
    /// where the person saw it.
    public func changeCandidateTrack(
        _ candidateKey: Data,
        _ trackId: String,
        _ file: BridgeAudioFile?,
        _ change: BridgeTrackChange
    ) async throws {
        try await operations.changeCandidateTrack(
            candidateKey,
            trackId,
            file,
            change
        )
    }

    /// Commit a candidate from what core stores for it, a pane command.
    public func startImport(_ candidateKey: Data) async throws
        -> BridgePaneOutcome
    {
        try await operations.startImport(candidateKey)
    }

    @MainActor
    public func setIdentifyAutomatically(_ enabled: Bool) async throws {
        try await operations.setIdentifyAutomatically(enabled)
    }

    /// Switch one source of a catalog on or off, as its switch in Settings
    /// does. Throws when core refuses, which is when it would leave nothing to
    /// ask.
    @MainActor
    public func setMetadataSourceEnabled(
        _ source: BridgeLookupCatalog,
        _ service: BridgeCatalogService,
        _ enabled: Bool
    ) async throws {
        try await operations.setMetadataSourceEnabled(source, service, enabled)
    }

    /// Ask `service` first of a catalog's sources.
    @MainActor
    public func setMetadataSourceFirst(
        _ source: BridgeLookupCatalog,
        _ service: BridgeCatalogService
    ) async throws {
        try await operations.setMetadataSourceFirst(source, service)
    }

    /// Import what an automatic run identifies as needing nothing, or stop.
    @MainActor
    public func setImportWhenIdentified(_ enabled: Bool) async throws {
        try await operations.setImportWhenIdentified(enabled)
    }

    /// Where an import goes: this device or the cloud.
    @MainActor
    public func setImportDestination(_ destination: BridgeImportDestination)
        async throws
    {
        try await operations.setImportDestination(destination)
    }

    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    ) {
        self.init(
            operations: .live(handle: handle, unanswered: unanswered),
            unanswered: unanswered
        )
    }

    /// What one candidate has in flight, for a screen to pull; `nil` where
    /// no bridge is behind the importer.
    public func subscribeCandidateRuntime(_ key: Data)
        -> CandidateRuntimeSubscription?
    {
        operations.subscribeCandidateRuntime(key)
    }

    /// The match cards of the identify state one candidate's pane shows, for
    /// a screen to pull; `nil` where no bridge is behind the importer.
    public func subscribeCandidateCards(_ key: Data)
        -> CandidateCardsSubscription?
    {
        operations.subscribeCandidateCards(key)
    }

    /// The head of the search one candidate holds, for a screen to pull; `nil` where no bridge is behind
    /// the importer.
    public func subscribeCandidateSearchHead(_ key: Data)
        -> CandidateSearchHeadSubscription?
    {
        operations.subscribeCandidateSearchHead(key)
    }

    /// Each source's part of the typed search one candidate holds, for a screen to pull; `nil` where no bridge is behind
    /// the importer.
    public func subscribeCandidateSearchSources(_ key: Data)
        -> CandidateSearchSourcesSubscription?
    {
        operations.subscribeCandidateSearchSources(key)
    }

    /// The match cards of the typed search one candidate holds, for a screen to pull; `nil` where no bridge is behind
    /// the importer.
    public func subscribeCandidateSearchCards(_ key: Data)
        -> CandidateSearchCardsSubscription?
    {
        operations.subscribeCandidateSearchCards(key)
    }
}
