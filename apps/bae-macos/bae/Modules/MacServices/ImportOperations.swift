import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

/// The calls the importer makes to core, as values a test can replace.
struct ImportOperations: Sendable {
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
    let sheetLineChoices:
        @Sendable () -> KeyedDetailQuery<
            BridgeSheetLineOptions, BridgeSheetLineId
        >
    let editCandidateLookupChoices:
        @Sendable (Data, BridgeLookupChoiceEdit) async throws ->
            BridgePaneOutcome
    let rerunIdentifyForCandidate: @Sendable (Data) -> Void
    let cancelAllIdentification: @Sendable () async throws -> Void
    let cancelCandidateIdentification: @Sendable (Data) async throws -> Void
    let cancelAllImports: @Sendable () -> Void
    let identifyAutomatically: @Sendable (Data) async throws -> Void
    let retryCandidateCover: @Sendable (Data) async throws -> BridgePaneOutcome
    let setCandidateCover:
        @Sendable (Data, BridgeCoverSelection) async throws -> Void
    let setCandidateEditField:
        @Sendable (Data, BridgeCandidateEditField, String) async throws ->
            Void
    let changeCandidateLabels:
        @Sendable (Data, [BridgeLabelChange]) async throws -> Void
    let changeCandidateBarcodes:
        @Sendable (Data, [BridgeBarcodeChange]) async throws -> Void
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
        @MainActor @Sendable (BridgeLookupCatalog, BridgeCatalogService, Bool)
            async throws -> Void
    let setMetadataSourceFirst:
        @MainActor @Sendable (BridgeLookupCatalog, BridgeCatalogService)
            async throws -> Void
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
            sheetLineChoices: {
                let subscription = handle.import().subscribeSheetLineChoices()
                return KeyedDetailQuery(
                    setId: { try subscription.setId(id: $0) },
                    values: PulledValues(subscription, unanswered: unanswered) {
                        KeyedDetailDelivery(id: $0.id, value: $0.value)
                    }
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
            retryCandidateCover: {
                try await handle.import()
                    .retryCandidateCover(candidateKey: $0)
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
            changeCandidateLabels: {
                try await handle.import()
                    .changeCandidateLabels(
                        candidateKey: $0,
                        changes: $1
                    )
            },
            changeCandidateBarcodes: {
                try await handle.import()
                    .changeCandidateBarcodes(
                        candidateKey: $0,
                        changes: $1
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
                        service: $1,
                        enabled: $2
                    )
            },
            setMetadataSourceFirst: {
                try await handle.settings()
                    .setMetadataSourceFirst(source: $0, service: $1)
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
