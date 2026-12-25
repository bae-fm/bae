import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

private struct ImportOperations: Sendable {
    let candidateSourceFolders: @Sendable (Data) async throws -> [Data]
    let combineFolder:
        @Sendable (BridgeFolderReleaseDecisionKey) async throws -> Data
    let separateCandidate: @Sendable (Data) async throws -> Void
    let addWatchedFolder: @Sendable (Data) async throws -> Void
    let removeWatchedFolder: @Sendable (Data) async throws -> Void
    let refreshWatchedFolder: @Sendable (Data) async throws -> Void
    let setSheetBinding:
        @Sendable (Data, String, String, String?) async throws -> Void
    let applyCandidateExternalMetadata:
        @Sendable (Data, BridgePressingLink, BridgeCatalogApply?) async throws
            -> BridgePaneOutcome
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let catalogApply: @Sendable () -> (any CatalogApplySource)?
    let applyCandidateFileMetadata:
        @Sendable (Data) async throws -> BridgePaneOutcome
    let keepCandidateDraft: @Sendable (Data) async throws -> BridgePaneOutcome
    let linkCandidateSharedAlbum:
        @Sendable (Data) async throws -> BridgePaneOutcome
    let unlinkCandidateRelease:
        @Sendable (Data) async throws -> BridgePaneOutcome
    let clearCandidateMetadata: @Sendable (Data) async throws -> UInt64
    let setSheetPlace:
        @Sendable (Data, String, BridgeSheetPlace) async throws -> Void
    let autoIdentifyRelease: @Sendable (String) async throws -> Void
    let editReleaseLookupChoices:
        @Sendable (String, BridgeLookupChoiceEdit) async throws -> Void
    let endReleaseIdentification: @Sendable (String) async throws -> Void
    let startCandidateSearch:
        @Sendable (Data, BridgeSearchQuery) async throws -> Void
    let retryCandidateSearch: @Sendable (Data) async throws -> Void
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let subscribeCandidateRuntime:
        @Sendable (Data) -> CandidateRuntimeSubscription?
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let subscribeCandidateCards: @Sendable (Data) -> CandidateCardsSubscription?
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let subscribeCandidateSearchHead:
        @Sendable (Data) -> CandidateSearchHeadSubscription?
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let subscribeCandidateSearchSources:
        @Sendable (Data) -> CandidateSearchSourcesSubscription?
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let subscribeCandidateSearchCards:
        @Sendable (Data) -> CandidateSearchCardsSubscription?
    /// `nil` where no bridge is behind the importer: a shot or a test.
    let folderImages: @Sendable () -> FolderImagesQuery?
    let coverGallery:
        @Sendable () -> KeyedDetailQuery<
            BridgeCoverGallery, GalleryRequest<Data>
        >
    let editCandidateLookupChoices:
        @Sendable (Data, BridgeLookupChoiceEdit) async throws ->
            BridgePaneOutcome
    let rerunIdentifyForCandidate: @Sendable (Data) -> Void
    let cancelAllIdentification: @Sendable () async throws -> Void
    let cancelCandidateIdentification: @Sendable (Data) async throws -> Void
    let cancelAllImports: @Sendable () -> Void
    let identifyAutomatically: @Sendable (Data) async throws -> Void
    let setCandidateCover:
        @Sendable (Data, BridgeCoverSelection) async throws -> Void
    let setCandidateEditField:
        @Sendable (Data, BridgeCandidateEditField, String) async throws ->
            Void
    let setCandidateLabels:
        @Sendable (Data, [BridgeRawLabelEdit]) async throws -> Void
    let setCandidateBarcodes: @Sendable (Data, [String]) async throws -> Void
    let setCandidateAlbum:
        @Sendable (Data, BridgeAlbumPick) async throws -> Void
    let readCandidateDocument: @Sendable (Data, String) async throws -> String
    let setCandidatePressingFact:
        @Sendable (Data, BridgePressingFactEdit) async throws -> Void
    let editCandidateAlbumPeople:
        @Sendable (Data, BridgeCreditsEdit) async throws -> Void
    let changeCandidateTrack:
        @Sendable (Data, String, BridgeAudioFile?, BridgeTrackChange)
            async throws -> Void
    let startImport: @Sendable (Data) async throws -> BridgePaneOutcome
    let setIdentifyAutomatically:
        @MainActor @Sendable (Bool) async throws -> Void
    let setMetadataSourceEnabled:
        @MainActor @Sendable (BridgeLookupCatalog, Bool) async throws -> Void
    let setImportWhenIdentified:
        @MainActor @Sendable (Bool) async throws -> Void
    let setImportDestination:
        @MainActor @Sendable (BridgeImportDestination) async throws -> Void
}

extension ImportOperations {
    // Flat forwarding from AppHandleProtocol into immutable operation values.
    // swiftlint:disable:next function_body_length
    static func live(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?
    )
        -> ImportOperations
    {
        ImportOperations(
            candidateSourceFolders: {
                try await handle.import().candidateSourceFolders(key: $0)
            },
            combineFolder: {
                try await handle.import().combineFolder(key: $0)
            },
            separateCandidate: {
                try await handle.import().separateCandidate(key: $0)
            },
            addWatchedFolder: {
                try await handle.import().addWatchedFolder(path: $0)
            },
            removeWatchedFolder: {
                try await handle.import().removeWatchedFolder(path: $0)
            },
            refreshWatchedFolder: {
                try await handle.import().refreshWatchedFolder(path: $0)
            },
            setSheetBinding: {
                try await handle.import()
                    .setSheetBinding(
                        candidateKey: $0,
                        sheetFileId: $1,
                        fileReference: $2,
                        audioFileId: $3
                    )
            },
            applyCandidateExternalMetadata: {
                try await handle.import()
                    .selectCandidateRelease(
                        candidateKey: $0,
                        link: $1,
                        apply: $2
                    )
            },
            catalogApply: {
                let calls = handle.import()
                return BridgedCatalogApply(
                    calls.catalogApply(),
                    unanswered: unanswered
                ) {
                    calls.subscribeCatalogApplyStep(apply: $0)
                }
            },
            applyCandidateFileMetadata: {
                try await handle.import()
                    .readCandidateFileTags(candidateKey: $0)
            },
            keepCandidateDraft: {
                try await handle.import().keepCandidateDraft(candidateKey: $0)
            },
            linkCandidateSharedAlbum: {
                try await handle.import()
                    .linkCandidateSharedAlbum(candidateKey: $0)
            },
            unlinkCandidateRelease: {
                try await handle.import()
                    .unlinkCandidateRelease(candidateKey: $0)
            },
            clearCandidateMetadata: {
                try await handle.import()
                    .clearCandidateMetadata(candidateKey: $0)
            },
            setSheetPlace: {
                try await handle.import()
                    .setSheetPlace(
                        candidateKey: $0,
                        sheetFileId: $1,
                        place: $2
                    )
            },
            autoIdentifyRelease: {
                try await handle.import().autoIdentifyRelease(releaseId: $0)
            },
            editReleaseLookupChoices: {
                try await handle.import()
                    .editReleaseLookupChoices(
                        releaseId: $0,
                        edit: $1
                    )
            },
            endReleaseIdentification: {
                try await handle.import()
                    .endReleaseIdentification(releaseId: $0)
            },
            startCandidateSearch: {
                try await handle.import()
                    .startCandidateSearch(
                        candidateKey: $0,
                        query: $1
                    )
            },
            retryCandidateSearch: {
                try await handle.import().retryCandidateSearch(candidateKey: $0)
            },
            subscribeCandidateRuntime: {
                handle.import().subscribeCandidateRuntime(candidateKey: $0)
            },
            subscribeCandidateCards: {
                handle.import().subscribeCandidateCards(candidateKey: $0)
            },
            subscribeCandidateSearchHead: {
                handle.import().subscribeCandidateSearchHead(candidateKey: $0)
            },
            subscribeCandidateSearchSources: {
                handle.import()
                    .subscribeCandidateSearchSources(candidateKey: $0)
            },
            subscribeCandidateSearchCards: {
                handle.import().subscribeCandidateSearchCards(candidateKey: $0)
            },
            folderImages: {
                FolderImagesQuery(
                    handle.import().subscribeFolderImages(),
                    unanswered: unanswered
                )
            },
            coverGallery: {
                KeyedDetailQuery(
                    handle.import().subscribeCoverGallery(),
                    unanswered: unanswered
                )
            },
            editCandidateLookupChoices: {
                try await handle.import()
                    .editCandidateLookupChoices(
                        candidateKey: $0,
                        edit: $1
                    )
            },
            rerunIdentifyForCandidate: {
                handle.import().rerunIdentifyForCandidate(candidateKey: $0)
            },
            cancelAllIdentification: {
                try await handle.import().cancelAllIdentification()
            },
            cancelCandidateIdentification: {
                try await handle.import()
                    .cancelCandidateIdentification(candidateKey: $0)
            },
            cancelAllImports: {
                handle.import().cancelAllImports()
            },
            identifyAutomatically: {
                try await handle.import()
                    .identifyAutomatically(candidateKey: $0)
            },
            setCandidateCover: {
                try await handle.import()
                    .setCandidateCover(candidateKey: $0, cover: $1)
            },
            setCandidateEditField: {
                try await handle.import()
                    .setCandidateEditField(
                        candidateKey: $0,
                        field: $1,
                        value: $2
                    )
            },
            setCandidateLabels: {
                try await handle.import()
                    .setCandidateLabels(
                        candidateKey: $0,
                        labels: $1
                    )
            },
            setCandidateBarcodes: {
                try await handle.import()
                    .setCandidateBarcodes(
                        candidateKey: $0,
                        barcodes: $1
                    )
            },
            setCandidateAlbum: {
                try await handle.import()
                    .setCandidateAlbum(
                        candidateKey: $0,
                        pick: $1
                    )
            },
            readCandidateDocument: {
                try await handle.import()
                    .readCandidateDocument(
                        candidateKey: $0,
                        fileId: $1
                    )
            },
            setCandidatePressingFact: {
                try await handle.import()
                    .setCandidatePressingFact(
                        candidateKey: $0,
                        fact: $1
                    )
            },
            editCandidateAlbumPeople: {
                try await handle.import()
                    .editCandidateAlbumPeople(candidateKey: $0, edit: $1)
            },
            changeCandidateTrack: {
                try await handle.import()
                    .changeCandidateTrack(
                        candidateKey: $0,
                        trackId: $1,
                        file: $2,
                        change: $3
                    )
            },
            startImport: {
                try await handle.import().startImport(candidateKey: $0)
            },
            setIdentifyAutomatically: {
                try await handle.settings()
                    .setIdentifyAutomatically(enabled: $0)
            },
            setMetadataSourceEnabled: {
                try await handle.settings()
                    .setMetadataSourceEnabled(
                        source: $0,
                        enabled: $1
                    )
            },
            setImportWhenIdentified: {
                try await handle.settings().setImportWhenIdentified(enabled: $0)
            },
            setImportDestination: {
                try await handle.settings()
                    .setImportDestination(destination: $0)
            }
        )
    }
}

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
        setCandidateCover:
            @escaping @Sendable (Data, BridgeCoverSelection) async throws ->
            Void = { _, _ in },
        setCandidateEditField:
            @escaping @Sendable (Data, BridgeCandidateEditField, String)
            async throws -> Void = { _, _, _ in },
        setCandidateLabels:
            @escaping @Sendable (Data, [BridgeRawLabelEdit]) async throws
            -> Void = { _, _ in },
        setCandidateBarcodes:
            @escaping @Sendable (Data, [String]) async throws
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
                BridgeLookupCatalog, Bool
            ) async throws -> Void = { _, _ in },
        setImportWhenIdentified:
            @escaping @MainActor @Sendable (Bool) async throws -> Void = { _ in
            },
        setImportDestination:
            @escaping @MainActor @Sendable (BridgeImportDestination)
            async throws -> Void = { _ in }
    ) {
        unanswered = nil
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
            editCandidateLookupChoices: editCandidateLookupChoices,
            rerunIdentifyForCandidate: rerunIdentifyForCandidate,
            cancelAllIdentification: cancelAllIdentification,
            cancelCandidateIdentification: cancelCandidateIdentification,
            cancelAllImports: cancelAllImports,
            identifyAutomatically: identifyAutomatically,
            setCandidateCover: setCandidateCover,
            setCandidateEditField: setCandidateEditField,
            setCandidateLabels: setCandidateLabels,
            setCandidateBarcodes: setCandidateBarcodes,
            setCandidateAlbum: setCandidateAlbum,
            readCandidateDocument: readCandidateDocument,
            setCandidatePressingFact: setCandidatePressingFact,
            editCandidateAlbumPeople: editCandidateAlbumPeople,
            changeCandidateTrack: changeCandidateTrack,
            startImport: startImport,
            setIdentifyAutomatically: setIdentifyAutomatically,
            setMetadataSourceEnabled: setMetadataSourceEnabled,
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

    /// Record the cover this candidate commits with. A save can download the
    /// picture from its catalog while another is asked for, so one candidate's
    /// saves reach core one at a time, in the order the person made them.
    @MainActor
    public func setCandidateCover(
        _ candidateKey: Data,
        _ cover: BridgeCoverSelection
    ) async throws {
        let write = operations.setCandidateCover
        try await coverWrites[candidateKey]
            .perform(counting: unanswered) {
                try await write(candidateKey, cover)
            }
    }

    /// Run `write` as the next draft write of `candidateKey`, once core
    /// stored the pane's field edits. `endEditing` sends those at this call,
    /// and `write` takes its turn then: behind their writes, and ahead of each
    /// write asked for later. Answers what core answered `write`, or nil when
    /// core refused the text or an earlier write, and `write` did not run. A
    /// cancel of the caller keeps a `write` that has not started from running.
    /// One that has started goes on: core finishes a write it has begun, so
    /// the next write waits until this one ends.
    @MainActor
    public func writeDraft(
        _ candidateKey: Data,
        after endEditing:
            @MainActor (Data) async -> Task<CommitAnswer, Never>,
        _ write:
            @escaping @MainActor () async throws -> BridgePaneOutcome
    ) async throws -> BridgePaneOutcome? {
        let stored = await endEditing(candidateKey)
        let writes = draftWrites[candidateKey]
        let unanswered = unanswered
        // Asked in a task of its own, which runs after those of the fields'
        // writes and of `stored`, made above, so that its turn comes after
        // theirs.
        let turn = Task {
            try await writes.perform(
                counting: unanswered,
                refusal: BridgePaneOutcome?.some(.failed)
            ) { () -> BridgePaneOutcome? in
                guard await stored.value == .stored else { return nil }
                try Task.checkCancellation()
                // In a task of its own: a cancel would drop the call to core
                // while core goes on with the write.
                return try await Task { try await write() }.value
            }
        }
        return try await withTaskCancellationHandler {
            try await turn.value
        } onCancel: {
            turn.cancel()
        }
    }

    /// How many changes to the drafts and covers of `candidateKeys` core has
    /// refused.
    @MainActor
    public func refusedChanges(to candidateKeys: Set<Data>) -> Int {
        draftWrites.failures(of: candidateKeys)
            + coverWrites.failures(of: candidateKeys)
    }

    /// Returns once no change to a draft or a cover of `candidateKeys` waits
    /// for core's answer, those the person makes while this waits included.
    /// Call it from a task.
    @MainActor
    public func changesAnswered(for candidateKeys: Set<Data>) async {
        repeat {
            // A task made now runs after those made before it, in which the
            // person's commands take their turns.
            await Task {}.value
            await draftWrites.allEnded(
                of: candidateKeys,
                counting: unanswered
            )
            await coverWrites.allEnded(
                of: candidateKeys,
                counting: unanswered
            )
        } while draftWrites.hasUnended(of: candidateKeys)
    }

    /// Record one album-level metadata field as the user left it.
    public func setCandidateEditField(
        _ candidateKey: Data,
        _ field: BridgeCandidateEditField,
        _ value: String
    ) async throws {
        try await operations.setCandidateEditField(candidateKey, field, value)
    }

    /// Record this candidate's label rows as the user left them.
    public func setCandidateLabels(
        _ candidateKey: Data,
        _ labels: [BridgeRawLabelEdit]
    ) async throws {
        try await operations.setCandidateLabels(candidateKey, labels)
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

    /// Record this candidate's barcode rows as the person left them.
    public func setCandidateBarcodes(
        _ candidateKey: Data,
        _ barcodes: [String]
    ) async throws {
        try await operations.setCandidateBarcodes(candidateKey, barcodes)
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

    /// Ask, or stop asking, one metadata source — the same write behind the
    /// Find online header's checkboxes and the Settings ones. Throws when core
    /// refuses, which is when it would leave nothing to ask.
    @MainActor
    public func setMetadataSourceEnabled(
        _ source: BridgeLookupCatalog,
        _ enabled: Bool
    ) async throws {
        try await operations.setMetadataSourceEnabled(source, enabled)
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
