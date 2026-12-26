import AppKit
import BaeKit
import Foundation

@testable import MacServices

/// Fixtures for the import candidate list and its rows.
extension PreviewData {
    // MARK: - Triage sidebar

    /// A `BridgeTriageRow` fixture for an existing `Candidate` fixture.
    static func triageRow(
        for candidate: Candidate,
        placement: BridgeTriagePlacement,
        cover: BridgeCoverImageSource? = nil,
        importStatus: BridgeTriageImportStatus? = nil,
        metadataProvenance: BridgeMetadataProvenance? = nil,
        reading: BridgeTriageReading = .unidentified,
        live: BridgeTriageListLiveState = triageLive([])
    ) -> BridgeTriageRow {
        BridgeTriageRow(
            candidateKey: candidate.key,
            folderName: candidate.displayName,
            watchedFolderPath: importWatchedFolderPath,
            actionable: true,
            placement: placement,
            live: live,
            cover: cover,
            importStatus: importStatus,
            metadataProvenance: metadataProvenance,
            reading: reading
        )
    }

    /// A shot candidate: a folder under the import root.
    static func importTabFolder(
        path: String,
        name: String
    ) -> Candidate {
        Candidate(
            folder: BridgeFolderCandidate(
                parts: [],
                candidateKey: Data("\(importRootPath)/\(path)".utf8),
                folderPath: Data("\(importRootPath)/\(path)".utf8),
                sourceFolderName: name,
                watchedFolderPath: importWatchedFolderPath,
                files: bridgeCandidateFiles,
                skipped: false,
            ),
            folders: .one(folderPath: Data("\(importRootPath)/\(path)".utf8))
        )
    }

    static let importTabSeveralMatchesCandidate = importTabFolder(
        path: "Album Title Five",
        name: "Album Title Five"
    )

    public static let importTabDisagreementCandidate = importTabFolder(
        path: "Album Title Six - Remaster",
        name: "Album Title Six - Remaster"
    )

    static let importTabNoTracklistCandidate = importTabFolder(
        path: "Album Title Seven",
        name: "Album Title Seven"
    )

    static let importTabAlreadyInLibraryCandidate = importTabFolder(
        path: "Album Title Eight - Reissue",
        name: "Album Title Eight - Reissue"
    )

    static let importTabNoMatchCandidate = importTabFolder(
        path: "Unmatched Folder",
        name: "Unmatched Folder"
    )

    static let importTabIdentifyingCandidate = importTabFolder(
        path: "Queued Folder",
        name: "Queued Folder"
    )

    @MainActor
    private static let importTabGroupedReadyCandidate = paneFixture(
        folder: BridgeFolderCandidate(
            parts: [],
            candidateKey: Data(
                "\(importRootPath)/Artist Collection/Album Title Nine".utf8
            ),
            folderPath: Data(
                "\(importRootPath)/Artist Collection/Album Title Nine".utf8
            ),
            sourceFolderName: "Album Title Nine",
            watchedFolderPath: importWatchedFolderPath,
            files: bridgeCandidateFiles,
            skipped: false,
        ),
        files: bridgeCandidateFiles,
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(
                catalog: releaseDetailBridge.source,
                key: releaseDetailBridge.releaseId
            )
        ),
        edit: confirmEditValues,
        mapping: everyRowKindMappingTable,
        cover: releaseDetailBridge.defaultCover,
        albumPeople: editMetadataAlbumArtists
    )
    .candidate

    @MainActor
    private static let importTabGroupedCandidates = [
        importTabGroupedReadyCandidate,
        importTabFolder(
            path: "Artist Collection/Album Title Ten",
            name: "Album Title Ten"
        ),
    ]

    private static let importTabUnidentifiedCandidate = importTabFolder(
        path: "Release Folder Eleven",
        name: "Release Folder Eleven"
    )

    private static let importTabTaggedCandidate = importTabFolder(
        path: "Release Folder Twelve",
        name: "Release Folder Twelve"
    )

    private static let importTabIdentifiedCandidate = importTabFolder(
        path: "Release Folder Thirteen",
        name: "Release Folder Thirteen"
    )

    private static let importTabIdentifiedSeveralMatchesCandidate =
        importTabFolder(
            path: "Release Folder Fourteen",
            name: "Release Folder Fourteen"
        )

    /// No draft yet: the row shows its folder and the folder's image.
    public static let triageRowUnidentified = triageRow(
        for: importTabUnidentifiedCandidate,
        placement: .pending,
        cover: .local(file: previewArtFile("Front.png"))
    )

    /// A draft read off the folder's tags.
    public static let triageRowPrefilledFromTags = triageRow(
        for: importTabTaggedCandidate,
        placement: .pending,
        cover: .local(file: previewArtFile("Front.png")),
        metadataProvenance: .fileMetadata,
        reading: .prefilled(
            album: BridgeAlbumLine.titleAndPeople(
                title: "Album Title Twelve",
                artistLine: .named("Artist Name")
            )
        )
    )

    /// Both catalogs a pick paired; the draft was read from MusicBrainz.
    static let identifiedFromBothCatalogs = [
        BridgeReleaseRecord(
            catalog: .musicBrainz,
            url: PreviewData.web("https://musicbrainz.org/release/rel-paired")
        ),
        BridgeReleaseRecord(
            catalog: .discogs,
            url: PreviewData.web(
                "https://www.discogs.com/release/discogs-paired"
            )
        ),
    ]

    /// A pick that paired two catalogs' releases; the row names both.
    static let triageRowIdentifiedOnline = triageRow(
        for: importTabIdentifiedCandidate,
        placement: .pending,
        cover: .local(file: previewArtFile("Front.png")),
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(
                catalog: .musicBrainz,
                key: "rel-paired"
            )
        ),
        reading: .identified(
            album: BridgeAlbumLine.titleAndPeople(
                title: "Album Title Thirteen",
                artistLine: .named("Artist Name")
            ),
            records: identifiedFromBothCatalogs
        )
    )

    /// Identified, and still asked which of several pressings it is.
    static let triageRowIdentifiedSeveralMatches = triageRow(
        for: importTabIdentifiedSeveralMatchesCandidate,
        placement: .pending,
        cover: .local(file: previewArtFile("Front.png")),
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(
                catalog: .musicBrainz,
                key: "rel-several"
            )
        ),
        reading: .identified(
            album: BridgeAlbumLine.titleAndPeople(
                title: "Album Title Fourteen",
                artistLine: .named("Artist Name")
            ),
            records: identifiedFromBothCatalogs
        )
    )

    @MainActor
    public static let triageRowIdentified = triageRow(
        for: importTabCandidate,
        placement: .pending,
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(
                catalog: releaseDetailBridge.source,
                key: releaseDetailBridge.releaseId
            )
        ),
        live: triageLive([.import] + identifiedDraftCommands)
    )

    static let triageRowPickAPressing = triageRow(
        for: importTabSeveralMatchesCandidate,
        placement: .pending,
        importStatus: nil,
        live: triageLive(identifiedDraftCommands)
    )

    /// Two signals that named different releases.
    static let triageRowSeveralMatchesFromSignals = triageRow(
        for: importTabDisagreementCandidate,
        placement: .pending,
        live: triageLive(identifiedDraftCommands)
    )

    static let triageRowNoTracklist = triageRow(
        for: importTabNoTracklistCandidate,
        placement: .pending,
        live: triageLive(identifiedDraftCommands)
    )

    /// A release already in the library, importable like any other.
    static let triageRowAlreadyInLibrary = triageRow(
        for: importTabAlreadyInLibraryCandidate,
        placement: .pending,
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(
                catalog: releaseDetailBridge.source,
                key: releaseDetailBridge.releaseId
            )
        ),
        live: triageLive([.import] + identifiedDraftCommands)
    )

    static let triageRowNoMatch = triageRow(
        for: importTabNoMatchCandidate,
        placement: .pending,
        live: triageLive(
            identifiedDraftCommands,
            badge: BridgeRowBadge(
                says: .needsYou(reason: .notFound),
                tone: .attention
            )
        )
    )

    static let triageRowIdentifying = triageRow(
        for: importTabIdentifyingCandidate,
        placement: .pending,
        live: triageLive(
            [.skip],
            identifying: .running
        )
    )

    private static let importTabImportingCandidate = folderCandidates[2]
    private static let importTabDoneCandidate = folderCandidates[3]
    private static let importTabFailedCandidate = folderCandidates[4]

    /// Pending until its running import writes the release.
    static let triageRowImporting = triageRow(
        for: importTabImportingCandidate,
        placement: .pending,
        live: triageLive(
            [],
            status: .line(
                line: .importing(step: .running(phase: .measuringLoudness))
            )
        )
    )

    static let triageRowSkipped = triageRow(
        for: folderCandidates[1],
        placement: .skipped,
        live: triageLive([.restore])
    )

    /// A Done row: the row it was in Found, read from a catalog, its
    /// import status naming the release imported from it.
    public static let triageRowDoneImported = triageRow(
        for: importTabDoneCandidate,
        placement: .done,
        cover: .local(file: previewArtFile("Front.png")),
        importStatus: .complete(
            release: BridgeImportedRelease(
                releaseId: "preview-release",
                albumId: "preview-album"
            )
        ),
        metadataProvenance: .externalRelease(
            record: BridgeLookupRef(
                catalog: .musicBrainz,
                key: "rel-paired"
            )
        ),
        reading: .identified(
            album: BridgeAlbumLine.titleAndPeople(
                title: "Album Title Sixteen",
                artistLine: .named("Artist Name")
            ),
            records: identifiedFromBothCatalogs
        ),
        live: triageLive([.revealFolder])
    )

    /// A Done row read off its files' tags.
    public static let triageRowDoneFromTags = triageRow(
        for: folderCandidates[0],
        placement: .done,
        importStatus: .complete(
            release: BridgeImportedRelease(
                releaseId: "preview-release-tags",
                albumId: "preview-album-tags"
            )
        ),
        metadataProvenance: .fileMetadata,
        reading: .prefilled(
            album: BridgeAlbumLine.titleAndPeople(
                title: "Album Title",
                artistLine: .named("Artist Name")
            )
        ),
        live: triageLive([.revealFolder])
    )

    static let triageRowFailed = triageRow(
        for: importTabFailedCandidate,
        placement: .failed,
        importStatus: .error(
            // As the import's decode check words a truncated track.
            error: .Diagnostic(
                category: .import,
                detail:
                    "decode verification failed for 1 track(s): Seventh Track (track 7): decoded 2116800 of 10584000 expected frames (truncated body)"
            )
        ),
        live: triageLive(
            [.resetToFileMetadata, .clearMetadata],
            badge: BridgeRowBadge(says: .importError, tone: .failure)
        )
    )

    @MainActor
    private static let triageGroupedRows = [
        triageRow(
            for: importTabGroupedReadyCandidate,
            placement: .pending,
            metadataProvenance: .externalRelease(
                record: BridgeLookupRef(
                    catalog: releaseDetailBridge.source,
                    key: releaseDetailBridge.releaseId
                )
            ),
            live: triageLive([.import] + identifiedDraftCommands)
        ),
        triageRow(
            for: importTabGroupedCandidates[1],
            placement: .pending,
            live: triageLive(unidentifiedDraftCommands)
        ),
    ]

    @MainActor
    static let importTabCandidates =
        [
            importTabCandidate,
            importTabSeveralMatchesCandidate,
            importTabDisagreementCandidate,
            importTabNoTracklistCandidate,
            importTabAlreadyInLibraryCandidate,
            importTabNoMatchCandidate,
            importTabIdentifyingCandidate,
            importTabImportingCandidate,
            importTabDoneCandidate,
            importTabFailedCandidate,
            folderCandidates[1],
        ] + importTabGroupedCandidates

    private static let importTabGroupKey = BridgeFolderReleaseDecisionKey(
        watchedFolderPath: importWatchedFolderPath,
        relativeFolder: Data("Artist Collection".utf8)
    )

    @MainActor
    private static let importTabPendingRows = [
        triageRowIdentified,
        triageRowPickAPressing,
        triageRowSeveralMatchesFromSignals,
        triageRowNoTracklist,
        triageRowAlreadyInLibrary,
        triageRowNoMatch,
        triageRowIdentifying,
        triageRowImporting,
        triageRowFailed,
    ]

    /// The rows the Done tab shows: the ones they were in Found.
    private static let importTabDoneRows = [
        triageRowDoneImported
    ]

    @MainActor
    static func importTabItems(
        _ tab: BridgeTriageTab
    ) -> [BridgeImportListItem] {
        switch tab {
        case .pending:
            let header = groupHeader(
                key: importTabGroupKey,
                name: "Artist Collection",
                entryCount: UInt32(triageGroupedRows.count)
            )
            return importTabPendingRows.map(candidateItem)
                + [.groupHeader(header: header)]
                + triageGroupedRows.map {
                    candidateItem(
                        $0,
                        group: BridgeImportGroupMember(
                            header: header,
                            last: $0.candidateKey
                                == triageGroupedRows.last?.candidateKey
                        )
                    )
                }
        case .done:
            return importTabDoneRows.map(candidateItem)
        case .skipped:
            return [candidateItem(triageRowSkipped)]
                + invalidCandidates.map(invalidItem)
        }
    }

    @MainActor
    private static let importTabSummary = importQueueSummary(
        hasWatchedFolders: true,
        hasGroups: true
    )

    /// A shot row's live state whose row offers each of `actions` for
    /// itself.
    public static func triageLive(
        _ actions: [BridgeCandidateAction],
        identifying: BridgeIdentifyingStep? = nil,
        badge: BridgeRowBadge? = nil,
        status: BridgeTriageRowStatus? = nil
    ) -> BridgeTriageListLiveState {
        BridgeTriageListLiveState(
            identifying: identifying,
            offers: rowOffers(actions),
            badge: badge,
            status: status
        )
    }

    /// What a row whose lookup is stored offers over its draft: no
    /// Identify, since the stored lookup is shown as it stood.
    private static let identifiedDraftCommands: [BridgeCandidateAction] = [
        .resetToFileMetadata, .clearMetadata, .skip, .revealFolder,
    ]

    /// What a row no lookup is stored for offers over its draft.
    private static let unidentifiedDraftCommands: [BridgeCandidateAction] =
        [.identify] + identifiedDraftCommands

    /// Every row the tab holds, on any tab, by candidate key.
    @MainActor
    private static func importTabRowsByKey() -> [Data: BridgeTriageRow] {
        let rows =
            importTabPendingRows + triageGroupedRows + importTabDoneRows
            + [triageRowSkipped]
        return Dictionary(
            rows.map { ($0.candidateKey, $0) },
            uniquingKeysWith: { first, _ in first }
        )
    }

    /// The failed folder check the pane states for a shot candidate.
    static let importTabFolderChecks: [Data: BridgeFolderCheck] = [
        importTabNoTracklistCandidate.key: .sourceTracksUnknown
    ]

    /// Where the pane places a shot candidate, from its list row.
    static func panePlacement(
        of row: BridgeTriageRow
    ) -> BridgeCandidatePanePlacement {
        switch row.placement {
        case .pending:
            .pending(folderCheck: importTabFolderChecks[row.candidateKey])
        case .failed:
            .pending(folderCheck: nil)
        case .skipped: .skipped
        case .done: .done
        }
    }

    /// The catalogs the pane states for a shot candidate, from its list row.
    static func paneRecords(of row: BridgeTriageRow) -> [BridgeReleaseRecord]? {
        switch row.reading {
        case .identified(_, let records), .identifiedAlbum(_, let records):
            records
        case .prefilled, .unidentified: nil
        }
    }

    /// How many entries each tab of the Import tab shot holds.
    static let importTabCounts = (
        pending: UInt32(11),
        done: UInt32(1),
        skipped: UInt32(1 + invalidCandidates.count)
    )

    @MainActor
    public static func importTabScene() -> ImportPreviewFixture {
        let store = ImportStore()
        store.applySummary(importTabSummary)
        let rows = importTabRowsByKey()
        let candidates = importTabCandidates.map { read in
            var candidate = read
            candidate.placement = rows[candidate.key]
                .map(panePlacement(of:))
            candidate.draft.summary?.records = rows[candidate.key]
                .flatMap(paneRecords(of:))
            candidate.live = rows[candidate.key]?.live.paneFixtureState
            return candidate
        }
        store.identificationProgress = IdentificationProgress(
            identified: 112,
            total: 130,
            fraction: 112.0 / 130.0
        )
        return ImportPreviewFixture(
            store: store,
            candidates: candidates,
            itemsByTab: [
                .pending: importTabItems(.pending),
                .done: importTabItems(.done),
                .skipped: importTabItems(.skipped),
            ],
            tabCounts: BridgeTriageTabCounts(
                pending: importTabCounts.pending,
                done: importTabCounts.done,
                skipped: importTabCounts.skipped
            )
        )
    }
}

private func rowOffers(_ actions: [BridgeCandidateAction])
    -> [BridgeSelectionOffer]
{
    actions.map { .fixture($0, count: 1, enabled: true) }
}

extension BridgeSelectionOffer {
    /// An offer of `action` as core sends it, in the action's group.
    public static func fixture(
        _ action: BridgeCandidateAction,
        count: UInt64,
        enabled: Bool
    ) -> BridgeSelectionOffer {
        let group: BridgeCandidateActionGroup =
            switch action {
            case .import, .cancelImport, .combine, .separate: .importing
            case .identify, .cancelIdentification, .retryIdentification,
                .resetToFileMetadata, .clearMetadata:
                .metadata
            case .skip, .restore: .placement
            case .revealFolder: .folder
            }
        return BridgeSelectionOffer(
            action: action,
            count: count,
            enabled: enabled,
            group: group
        )
    }
}

extension BridgeTriageListLiveState {
    var paneFixtureState: BridgeCandidateLiveState {
        let step: BridgeImportStep? =
            switch status {
            case .queuedToImport: .preparing(step: .queued)
            case .line(.importing(let step)): step
            default: nil
            }
        let reason: BridgeNeedsYouReason? =
            switch badge?.says {
            case .needsYou(let reason): reason
            default: nil
            }
        return BridgeCandidateLiveState(
            import: step,
            offers: offers,
            needsYou: reason
        )
    }
}

extension BridgeCandidateLiveState {
    /// A fixture row's live state whose row offers each of `actions` for
    /// itself, as core offers a row's own commands: for that one row, each
    /// enabled.
    init(
        import: BridgeImportStep? = nil,
        actions: [BridgeCandidateAction],
        needsYou: BridgeNeedsYouReason? = nil
    ) {
        self.init(
            import: `import`,
            offers: rowOffers(actions),
            needsYou: needsYou
        )
    }
}
