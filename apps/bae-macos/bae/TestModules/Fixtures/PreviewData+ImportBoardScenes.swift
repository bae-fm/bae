import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation

@testable import MacServices
@testable import ReleaseEditing

/// The import boards' stores and streams.
extension PreviewData {
    // MARK: - The boards' scenes

    /// What an import board lists and which folder it opens.
    public enum ImportBoard {
        /// The Found tab, Northbound as `northbound` has it, and `opening`
        /// opened in the pane; with none, the pane asks for a folder.
        case found(northbound: NorthboundStanding, opening: FoundPane?)
        /// The Found tab with Northbound importing, and five other folders
        /// selected together.
        case several
        /// The same five folders while Identify runs over them.
        case severalIdentifying
        /// The Imported tab, Northbound opened.
        case imported
        /// The Skipped tab, Harbor Waltz opened.
        case skipped

        var tab: BridgeTriageTab {
            switch self {
            case .found, .several, .severalIdentifying: .pending
            case .imported: .done
            case .skipped: .skipped
            }
        }

        /// How far through its step each running import is.
        var percents: [Data: UInt32] {
            switch self {
            case .found(let northbound, _): northbound.percents
            case .several, .severalIdentifying, .imported, .skipped:
                NorthboundStanding.importing.percents
            }
        }
    }

    /// The folder a Found board opens, as its pane shows it.
    public enum FoundPane: Equatable {
        /// Northbound on its draft, or on its running import when the list
        /// has it importing.
        case northbound
        /// Northbound on the draft of a picked release that has no track for
        /// two of the folder's audio files.
        case northboundAudioLeftOut
        /// Long Weekend on its draft, its import waiting its turn.
        case longWeekendQueued
        /// Low Tide Hours, a release the library already holds.
        case lowTideHours
        /// Field Recordings and its CUE sheets.
        case fieldRecordings
        /// untitled 07, with nothing read from its files.
        case untitled07
        /// Copper Sky, which no catalog has, on Find online's Search with
        /// its typed search out.
        case copperSky
        /// Copper Sky on Find online's Search while MusicBrainz keeps its
        /// typed search waiting.
        case copperSkyBusy
        /// Winter Kitchen, which no catalog has, on Find online's
        /// Automatic.
        case winterKitchen
        /// Low Tide Hours on Find online's Automatic while its run still
        /// waits on lookups.
        case lowTideHoursSearching
        /// Low Tide Hours on Find online's Automatic while MusicBrainz keeps
        /// its run waiting.
        case lowTideHoursBusy
        /// Low Tide Hours on Find online's Automatic after a lookup failed.
        case lowTideHoursLookupFailed
        /// Low Tide Hours on Find online's Automatic after its run found
        /// three releases.
        case lowTideHoursMatches(LowTideHoursMatches)
    }

    /// What a finished run of Low Tide Hours shows besides its three
    /// releases.
    public enum LowTideHoursMatches: Equatable {
        /// Nothing more.
        case plain
        /// Thirty catalog numbers that no release confirms.
        case longCatalog
        /// Ten ISRCs, and a pressing whose records state the year and the
        /// notes differently.
        case recordsDiffer
    }

    /// The store, lists, selection and streams of one import board: the
    /// counts, identify progress and imports running as the board shows
    /// them, the opened folder's read in the store, and what it has in
    /// flight.
    public struct ImportBoardScene {
        let fixture: ImportPreviewFixture
        let selection: ImportSelection
        let runtimes: [Data: CandidateIdentifyRead]
        let importPercents: LatestStream<UInt32>
        let outbox: OutboxStore
    }

    /// The Found list and its selected pane, if the board opens one.
    @MainActor
    private static func foundBoard(
        northbound: NorthboundStanding,
        pane: FoundPane?,
        in store: ImportStore
    ) throws -> ([BridgeImportListItem], ImportSelection) {
        let images = try FoundBoardImages()
        let items = foundItems(
            northbound: northbound,
            lowTideHoursOpen: pane == .lowTideHours,
            lowTideHoursLive: pane.flatMap(lowTideHoursLookupLive),
            images: images
        )
        guard let pane else {
            return (items, ImportSelection())
        }
        let fixture = try foundPaneFixture(
            pane,
            northbound: northbound,
            images: images
        )
        return (items, selectBoardCandidate(fixture, in: store))
    }

    /// The folder `pane` opens in the Found list, as its read answers it.
    @MainActor
    private static func foundPaneFixture(
        _ pane: FoundPane,
        northbound: NorthboundStanding,
        images: FoundBoardImages
    ) throws -> ImportPaneFixture {
        let fixture: ImportPaneFixture
        switch pane {
        case .northbound:
            let gallery = try northboundImages(cover: images.northbound)
            fixture = northboundDraftCandidate(
                images: gallery,
                live: northbound.live.paneFixtureState
            )
        case .northboundAudioLeftOut:
            fixture = northboundDraftCandidate(
                images: try northboundImages(cover: images.northbound),
                live: northbound.live.paneFixtureState,
                leftOutAudio: northboundLeftOutAudio
            )
        case .longWeekendQueued:
            fixture = longWeekendQueuedCandidate(
                cover: try boardImage("cover.jpg", art: "Long Weekend")
            )
        case .lowTideHours:
            fixture = lowTideHoursCandidate(cover: images.lookup.lowTideHours)
        case .fieldRecordings:
            fixture = fieldRecordingsCandidate(
                cover: .remote(image: images.fieldRecordings)
            )
        case .untitled07:
            fixture = untitledCandidate()
        case .copperSky, .copperSkyBusy:
            fixture = notFoundCandidate(
                copperSky,
                image: images.lookup.copperSky,
                session: paneSession(
                    presentation: .findOnline,
                    section: .search,
                    artist: copperSky.artist,
                    album: copperSky.album
                )
            )
        case .winterKitchen:
            fixture = notFoundCandidate(
                winterKitchen,
                image: images.lookup.winterKitchen,
                session: paneSession(presentation: .findOnline)
            )
        case .lowTideHoursSearching, .lowTideHoursBusy,
            .lowTideHoursLookupFailed:
            fixture = lowTideHoursCandidate(
                cover: images.lookup.lowTideHours,
                session: paneSession(presentation: .findOnline),
                inLibrary: false
            )
        case .lowTideHoursMatches:
            fixture = lowTideHoursCandidate(
                cover: images.lookup.lowTideHours,
                session: paneSession(presentation: .findOnline),
                inLibrary: false,
                live: needsYou(.matches(count: 3)).paneFixtureState
            )
        }
        return fixture
    }

    /// What the folder `board` opens has in flight, by its key: what
    /// identification found for it, and its typed search. The library of
    /// Winter Kitchen's board has no Discogs key, so its run asked
    /// MusicBrainz alone.
    static func boardRuntimes(
        _ board: ImportBoard
    ) throws -> [Data: CandidateIdentifyRead] {
        switch board {
        case .found(_, .copperSky?):
            [
                BoardFolder.copperSky.key: notFoundRuntime(
                    copperSky,
                    providers: [.musicBrainz, .discogs],
                    search: try copperSkySearch()
                )
            ]
        case .found(_, .copperSkyBusy?):
            [
                BoardFolder.copperSky.key: notFoundRuntime(
                    copperSky,
                    providers: [.musicBrainz, .discogs],
                    search: copperSkyBusySearch(),
                    musicbrainzBusy: true
                )
            ]
        case .found(_, .winterKitchen?):
            [
                BoardFolder.winterKitchen.key: notFoundRuntime(
                    winterKitchen,
                    providers: [.musicBrainz]
                )
            ]
        case .found(_, .lowTideHoursSearching?):
            [
                BoardFolder.lowTideHours.key: try lowTideHoursLookupRuntime(
                    .searching
                )
            ]
        case .found(_, .lowTideHoursBusy?):
            [
                BoardFolder.lowTideHours.key: try lowTideHoursLookupRuntime(
                    .searching,
                    musicbrainzBusy: true
                )
            ]
        case .found(_, .lowTideHoursLookupFailed?):
            [
                BoardFolder.lowTideHours.key: try lowTideHoursLookupRuntime(
                    .failed
                )
            ]
        case .found(_, .lowTideHoursMatches(let matches)?):
            [
                BoardFolder.lowTideHours.key: try lowTideHoursLookupRuntime(
                    .found(matches)
                )
            ]
        case .found, .several, .severalIdentifying, .imported, .skipped:
            [:]
        }
    }

    /// The upload of Northbound's release, a little under a third done.
    @MainActor
    static func northboundUploads() -> OutboxStore {
        OutboxStore(
            uploadsPaused: false,
            releaseProgress: .releaseUploads(holding: [
                boardImported(.northbound).releaseId:
                    BridgeReleaseUploadTransfer(
                        bar: BridgeUploadBar(
                            bytesDone: 10_900_000,
                            bytesTotal: 36_400_000,
                            fraction: 0.3
                        ),
                        throughputBps: 3_200_000
                    )
            ])
        )
    }

    /// One row selected, as core's selection read answers for it: the row,
    /// and what it offers.
    @MainActor
    static func boardSelection(
        _ single: BridgeSingleSelection,
        key: Data,
        offers: [BridgeSelectionOffer]
    ) -> ImportSelection {
        let selection = ImportSelection()
        selection.select([key])
        selection.apply(
            BridgeSelectionSummary(count: 1, single: single, offers: offers)
        )
        return selection
    }

    /// What a selection of five folders offers, two of them ready to
    /// import: every action the card lists, with how many it applies to.
    public static let fiveFolderSelectionSummary = BridgeSelectionSummary(
        count: 5,
        single: nil,
        offers: [
            (.import, 2), (.cancelImport, 0), (.combine, 0), (.separate, 0),
            (.identify, 5), (.cancelIdentification, 0),
            (.retryIdentification, 1), (.resetToFileMetadata, 5),
            (.clearMetadata, 5), (.skip, 5), (.restore, 0), (.revealFolder, 5),
        ]
        .map { action, count in
            BridgeSelectionOffer.fixture(
                action,
                count: count,
                enabled: count > 0
            )
        }
    )

    /// The five folders the several-selected board has chosen, and what the
    /// selection offers: two to import, one identification to retry, and the
    /// rest every folder can be told.
    @MainActor
    static var boardSeveralSelection: ImportSelection {
        selectingFiveFolders(ImportSelection())
    }

    /// The same selection while Identify runs over it, and never finishes.
    @MainActor
    private static var boardIdentifyingSelection: ImportSelection {
        let selection = selectingFiveFolders(
            .onList(
                operations: .stub(
                    progressStream: {
                        .bulkActionProgress(
                            holding: BridgeSelectionActionProgress(
                                completed: 2,
                                total: 5,
                                fraction: 0.4
                            )
                        )
                    },
                    run: { _, _, _, _ in try await Task.neverAnswers() }
                )
            )
        )
        selection.start(
            .identify,
            uiStore: UiStore(),
            around: { _, run in _ = await run() }
        )
        return selection
    }

    @MainActor
    private static func selectingFiveFolders(
        _ selection: ImportSelection
    ) -> ImportSelection {
        selection.select(
            Set(
                [
                    BoardFolder.lowTideHours, .copperSky, .smallHours,
                    .winterKitchen, .longWeekend,
                ]
                .map(\.key)
            )
        )
        selection.apply(fiveFolderSelectionSummary)
        return selection
    }

    /// Make a candidate's detail and selection available together.
    @MainActor
    static func selectBoardCandidate(
        _ fixture: ImportPaneFixture,
        in store: ImportStore
    ) -> ImportSelection {
        let candidate = fixture.candidate
        store.show(candidate)
        return boardSelection(
            .candidate(key: candidate.key),
            key: candidate.key,
            offers: fixture.head.live.offers
        )
    }

    @MainActor
    public static func importBoardScene(_ board: ImportBoard) throws
        -> ImportBoardScene
    {
        let store = ImportStore()
        store.applySummary(
            importQueueSummary(hasWatchedFolders: true, hasGroups: true)
        )
        let items: [BridgeImportListItem]
        let selection: ImportSelection
        switch board {
        case .found(let northbound, let pane):
            store.identificationProgress = IdentificationProgress(
                identified: 4,
                total: 10,
                fraction: 0.4
            )
            store.importsInFlight = 2
            (items, selection) = try foundBoard(
                northbound: northbound,
                pane: pane,
                in: store
            )
        case .several, .severalIdentifying:
            store.identificationProgress = IdentificationProgress(
                identified: 4,
                total: 10,
                fraction: 0.4
            )
            items = foundItems(
                northbound: .importing,
                images: try FoundBoardImages()
            )
            if case .several = board {
                selection = boardSeveralSelection
            }
            else {
                selection = boardIdentifyingSelection
            }
        case .imported:
            (items, selection) = try importedBoard(in: store)
        case .skipped:
            let artwork = try boardImage("folder.jpg", art: "Glass Harbor")
            (items, selection) = skippedBoard(artwork: artwork, in: store)
        }
        return try makeImportBoardScene(
            board,
            store: store,
            items: items,
            selection: selection
        )
    }

    @MainActor
    private static func importedBoard(in store: ImportStore) throws
        -> ([BridgeImportListItem], ImportSelection)
    {
        let cover = try northboundCover()
        let gallery = try northboundImages(cover: cover)
        func imported(_ folder: BoardFolder, title: String, artist: String)
            throws -> BridgeImportListItem
        {
            importedBoardItem(
                folder,
                summary: .titleAndPeople(
                    title: title,
                    artistLine: .named(artist)
                ),
                cover: try BoardArtwork.scannedFile(named: title)
            )
        }
        let otherRows = [
            try imported(.driftwood, title: "Driftwood", artist: "Mara Quill"),
            try imported(
                .glassHarbor,
                title: "Glass Harbor",
                artist: "Ines Varga Trio"
            ),
            try imported(
                .lateArrivals,
                title: "Late Arrivals",
                artist: "The Cold Assassins"
            ),
        ]
        let northbound = importedBoardItem(
            .northbound,
            summary: northboundSummary,
            cover: cover.file,
            stateLine: .uploading(
                releaseId: boardImported(.northbound).releaseId
            )
        )
        let selection = selectBoardCandidate(
            northboundImportedCandidate(images: gallery),
            in: store
        )
        return ([northbound] + otherRows, selection)
    }

    @MainActor
    private static func skippedBoard(
        artwork: BridgeMappingImage,
        in store: ImportStore
    ) -> ([BridgeImportListItem], ImportSelection) {
        let candidate = boardHarborWaltz(cover: artwork.file)
        let key = candidate.candidateKey
        store.showInvalidCandidate(
            boardHarborWaltzDetail(candidate: candidate, image: artwork)
        )
        return (
            [boardEmptyFolder, candidate].map(invalidItem),
            boardSelection(.invalidCandidate(key: key), key: key, offers: [])
        )
    }

    @MainActor
    private static func makeImportBoardScene(
        _ board: ImportBoard,
        store: ImportStore,
        items: [BridgeImportListItem],
        selection: ImportSelection
    ) throws -> ImportBoardScene {
        ImportBoardScene(
            fixture: ImportPreviewFixture(
                store: store,
                itemsByTab: [board.tab: items],
                tabCounts: BridgeTriageTabCounts(
                    pending: 10,
                    done: 4,
                    skipped: 2
                )
            ),
            selection: selection,
            runtimes: try boardRuntimes(board),
            importPercents: .importPercents(holding: board.percents),
            outbox: northboundUploads()
        )
    }
}
