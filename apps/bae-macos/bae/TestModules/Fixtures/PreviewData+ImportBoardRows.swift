import BaeKit
import Foundation

@testable import MacServices

/// The import boards' sidebar rows and lists.
extension PreviewData {
    // MARK: - Rows

    /// The actions a row with a draft offers.
    static let boardDraftActions: [BridgeCandidateAction] = [
        .import, .combine, .resetToFileMetadata, .clearMetadata, .skip,
        .revealFolder,
    ]

    /// `folder`'s row, with the draft `summary` sums up when there is one,
    /// read from the MusicBrainz release `record` when there is one, else from
    /// the files' tags.
    static func boardRow(
        _ folder: BoardFolder,
        summary: BridgeAlbumLine? = nil,
        record: String? = nil,
        cover: BridgeCoverImageSource?,
        placement: BridgeTriagePlacement = .pending,
        live: BridgeTriageListLiveState = triageLive(boardDraftActions),
        importStatus: BridgeTriageImportStatus? = nil
    ) -> BridgeTriageRow {
        triageRow(
            for: boardCandidate(folder),
            placement: placement,
            cover: cover,
            importStatus: importStatus,
            metadataProvenance: record.map {
                .externalRelease(
                    record: BridgeLookupRef(catalog: .musicBrainz, key: $0)
                )
            } ?? (summary == nil ? nil : .fileMetadata),
            reading: summary.map { album in
                record.map {
                    .identified(album: album, records: boardRecords($0))
                } ?? .prefilled(album: album)
            } ?? .unidentified,
            live: live
        )
    }

    /// A row the lookups left to the person, for `reason`.
    static func needsYou(
        _ reason: BridgeNeedsYouReason
    ) -> BridgeTriageListLiveState {
        triageLive(
            [
                .identify, .resetToFileMetadata, .clearMetadata, .skip,
                .revealFolder,
            ],
            badge: BridgeRowBadge(
                says: .needsYou(reason: reason),
                tone: .attention
            )
        )
    }

    /// How Northbound stands in the Found tab: running its import, or
    /// identified and waiting.
    public enum NorthboundStanding {
        case importing
        /// Its import waits on a MusicBrainz that turns everyone away.
        case waitingOnMusicBrainz
        case identified

        private static let importingStep = BridgeImportStep.running(
            phase: .measuringLoudness
        )

        var live: BridgeTriageListLiveState {
            switch self {
            case .importing:
                PreviewData.triageLive(
                    [],
                    status: .line(line: .importing(step: Self.importingStep))
                )
            case .waitingOnMusicBrainz:
                PreviewData.triageLive(
                    [],
                    status: .line(
                        line: .importing(
                            step: .preparing(step: .musicBrainzBusy)
                        )
                    )
                )
            case .identified:
                PreviewData.triageLive(PreviewData.boardDraftActions)
            }
        }

        /// How far through its step Northbound's import is, which a step
        /// that waits does not say.
        var percents: [Data: UInt32] {
            switch self {
            case .importing, .identified: [BoardFolder.northbound.key: 60]
            case .waitingOnMusicBrainz: [:]
            }
        }
    }

    static let fieldRecordingsGroupKey = BridgeFolderReleaseDecisionKey(
        watchedFolderPath: importWatchedFolderPath,
        relativeFolder: Data(BoardFolder.fieldRecordingsGroup.utf8)
    )

    /// The Found tab's rows as the boards list them.
    static func foundItems(
        northbound: NorthboundStanding,
        lowTideHoursOpen: Bool = false,
        lowTideHoursLive: BridgeTriageListLiveState? = nil,
        images: FoundBoardImages
    ) -> [BridgeImportListItem] {
        groupItems(cover: .remote(image: images.fieldRecordings))
            + lookupItems(
                lowTideHoursOpen: lowTideHoursOpen,
                lowTideHoursLive: lowTideHoursLive,
                images: images.lookup
            )
            + importItems(northbound: northbound, images: images)
    }

    /// Field Recordings' two discs, listed under their folder's header.
    static func groupItems(cover: BridgeCoverImageSource)
        -> [BridgeImportListItem]
    {
        let header = groupHeader(
            key: fieldRecordingsGroupKey,
            name: "Mara Quill \u{2014} Field Recordings (1979)",
            entryCount: 2
        )
        return [
            .groupHeader(header: header),
            candidateItem(
                boardRow(
                    .fieldRecordings,
                    summary: BridgeAlbumLine.titleAndPeople(
                        title: "Field Recordings",
                        artistLine: .named("Mara Quill")
                    ),
                    record: "board-field-recordings",
                    cover: cover
                ),
                group: BridgeImportGroupMember(header: header, last: false)
            ),
            candidateItem(
                boardRow(
                    .fieldRecordingsDisc2,
                    cover: nil,
                    live: triageLive(
                        [.skip, .revealFolder],
                        identifying: .running
                    )
                ),
                group: BridgeImportGroupMember(header: header, last: true)
            ),
        ]
    }

    /// The rows the lookups left to the person or have not reached.
    /// `lowTideHoursOpen` draws Low Tide Hours as the importable draft its
    /// open pane shows, with no badge.
    static func lookupItems(
        lowTideHoursOpen: Bool = false,
        lowTideHoursLive: BridgeTriageListLiveState? = nil,
        images: LookupBoardImages
    ) -> [BridgeImportListItem] {
        [
            candidateItem(
                lowTideHoursBoardRow(
                    cover: images.lowTideHours.file,
                    open: lowTideHoursOpen,
                    live: lowTideHoursLive
                )
            ),
            candidateItem(
                notFoundBoardRow(copperSky, cover: images.copperSky.file)
            ),
            candidateItem(
                boardRow(
                    .untitled07,
                    cover: nil,
                    live: needsYou(.nothingToLookUp)
                )
            ),
            candidateItem(
                boardRow(
                    .smallHours,
                    summary: BridgeAlbumLine.titleAndPeople(
                        title: "Small Hours",
                        artistLine: .named("Tomas Brell")
                    ),
                    cover: .local(file: images.smallHours),
                    live: triageLive(
                        [.skip, .revealFolder],
                        identifying: .queued
                    )
                )
            ),
            candidateItem(
                notFoundBoardRow(
                    winterKitchen,
                    cover: images.winterKitchen.file
                )
            ),
        ]
    }

    static func lowTideHoursBoardRow(
        cover: BridgeFileVersion,
        open: Bool = false,
        live: BridgeTriageListLiveState? = nil
    ) -> BridgeTriageRow {
        boardRow(
            .lowTideHours,
            summary: BridgeAlbumLine.titleAndPeople(
                title: "Low Tide Hours",
                artistLine: .named("Mara Quill")
            ),
            // A lookup still out or failed has named no record for the folder.
            record: live == nil ? "board-low-tide-hours" : nil,
            cover: .local(file: cover),
            live: live
                ?? (open
                    ? triageLive(boardDraftActions)
                    : needsYou(.matches(count: 3)))
        )
    }

    static func notFoundBoardRow(
        _ folder: NotFoundFolder,
        cover: BridgeFileVersion
    ) -> BridgeTriageRow {
        boardRow(
            folder.folder,
            summary: BridgeAlbumLine.titleAndPeople(
                title: folder.album,
                artistLine: .named(folder.artist)
            ),
            cover: .local(file: cover),
            live: needsYou(.notFound)
        )
    }

    /// Northbound and the other rows whose imports are queued or failed.
    static func importItems(
        northbound: NorthboundStanding,
        images: FoundBoardImages
    ) -> [BridgeImportListItem] {
        let northboundRow = boardRow(
            .northbound,
            summary: northboundSummary,
            record: "board-northbound",
            cover: .local(file: images.northbound.file),
            live: northbound.live
        )
        return [
            candidateItem(northboundRow),
            candidateItem(
                boardRow(
                    .longWeekend,
                    summary: BridgeAlbumLine.titleAndPeople(
                        title: "Long Weekend",
                        artistLine: .named("The Cold Assassins")
                    ),
                    record: "board-long-weekend",
                    cover: .local(file: images.longWeekend),
                    live: triageLive([], status: .queuedToImport)
                )
            ),
            candidateItem(paperLanternsFailedRow(cover: images.paperLanterns)),
        ]
    }

    private static func paperLanternsFailedRow(cover: BridgeFileVersion)
        -> BridgeTriageRow
    {
        boardRow(
            .paperLanterns,
            summary: BridgeAlbumLine.titleAndPeople(
                title: "Paper Lanterns",
                artistLine: .named("The Cold Assassins")
            ),
            cover: .local(file: cover),
            placement: .failed,
            live: triageLive(
                [.resetToFileMetadata, .clearMetadata],
                badge: BridgeRowBadge(
                    says: .importError,
                    tone: .failure
                )
            ),
            importStatus: .error(
                error: .Diagnostic(
                    category: .import,
                    detail: "Could not read 03 Second Floor.flac"
                )
            )
        )
    }

    /// The release a Done row's folder became.
    static func boardImported(_ folder: BoardFolder)
        -> BridgeImportedRelease
    {
        BridgeImportedRelease(
            releaseId: "board-release-\(folder.path)",
            albumId: "board-album-\(folder.path)"
        )
    }

    /// An Imported row, whose cover and upload belong to its library release.
    static func importedBoardItem(
        _ folder: BoardFolder,
        summary: BridgeAlbumLine,
        cover: BridgeFileVersion,
        stateLine: BridgeTriageStateLine? = nil
    ) -> BridgeImportListItem {
        candidateItem(
            boardRow(
                folder,
                summary: summary,
                record: "board-\(summary.title ?? folder.name)",
                cover: .local(file: cover),
                placement: .done,
                live: triageLive(
                    [.revealFolder],
                    status: stateLine.map { .line(line: $0) }
                ),
                importStatus: .complete(release: boardImported(folder))
            )
        )
    }

    // MARK: - Skipped

    /// The folder with no audio in it, which names only its folder.
    static let boardEmptyFolder = BridgeInvalidCandidate(
        candidateKey: BoardFolder.emptyFolder.key,
        folderPath: BoardFolder.emptyFolder.key,
        sourceFolderName: BoardFolder.emptyFolder.name,
        watchedFolderPath: importWatchedFolderPath,
        separable: false,
        reason: .noValidAudio,
        tags: nil,
        cover: nil
    )

    /// The folder whose tags name a release, two of its audio files
    /// damaged.
    static func boardHarborWaltz(cover: BridgeFileVersion)
        -> BridgeInvalidCandidate
    {
        BridgeInvalidCandidate(
            candidateKey: BoardFolder.harborWaltz.key,
            folderPath: BoardFolder.harborWaltz.key,
            sourceFolderName: BoardFolder.harborWaltz.name,
            watchedFolderPath: importWatchedFolderPath,
            separable: false,
            reason: .damagedAudio(count: 2),
            tags: BridgeSkippedTags(
                albumTitle: "Harbor Waltz",
                artist: .named("Ada Lindqvist")
            ),
            cover: .local(file: cover)
        )

    }
}
