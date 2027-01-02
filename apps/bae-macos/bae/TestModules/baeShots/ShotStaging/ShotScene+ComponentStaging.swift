import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import SwiftUI
import baeTestSupport

@testable import AlbumPage
@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness

// Fixtures that more than one component's capture file draws with.

extension ShotScene {
    /// Glass Harbor, in the cloud unless `status` says otherwise.
    public static func glassHarborRow(
        _ number: Int,
        status: BridgeStorageRowStatus = .inStorage,
        picture: BridgeImageRef? = nil
    ) -> BridgeStorageRow {
        storageRow(
            BoardRow(
                title: "Glass Harbor",
                artist: "Ines Varga Trio",
                media: PreviewData.media(.cd),
                status: status,
                files: 9,
                megabytes: 356,
                added: "2026-08-30"
            ),
            releaseId: "rel-shot-\(number)",
            albumId: "album-shot-\(number)",
            picture: picture
        )
    }

    static func copperSkyRow(
        _ number: Int,
        picture: BridgeImageRef? = nil
    ) -> BridgeStorageRow {
        storageRow(
            BoardRow(
                title: "Copper Sky",
                artist: "Odile Fen",
                media: PreviewData.media(.cd),
                status: .onOneDevice,
                files: 11,
                megabytes: 388,
                added: "2026-10-04"
            ),
            releaseId: "rel-shot-\(number)",
            albumId: "album-shot-\(number)",
            picture: picture
        )
    }

    /// The three releases the design system's previews list: Copper Sky on
    /// one device, Field Recordings uploading, Glass Harbor in the cloud,
    /// as releases 1 to 3, each with its cover, which `coverStore()` serves.
    public static func threeReleases() -> [BridgeStorageRow] {
        [
            copperSkyRow(1, picture: cover("Copper Sky")),
            fieldRecordingsRow(2, picture: cover("Field Recordings")),
            glassHarborRow(3, picture: cover("Glass Harbor")),
        ]
    }

    /// Field Recordings, its upload moving unless `step` says otherwise.
    public static func fieldRecordingsRow(
        _ number: Int,
        step: BridgeUploadStep = .sending,
        picture: BridgeImageRef? = nil
    ) -> BridgeStorageRow {
        storageRow(
            BoardRow(
                title: "Field Recordings",
                artist: "Mara Quill",
                media: PreviewData.media(.cd, 2),
                status: .uploading(step: step),
                files: 24,
                megabytes: 902,
                added: "2026-11-06"
            ),
            releaseId: "rel-shot-\(number)",
            albumId: "album-shot-\(number)",
            picture: picture
        )
    }

    /// The outbox with the upload of `releaseId`, `fraction` of its 902 MB
    /// sent.
    @MainActor
    public static func uploadingOutbox(_ releaseId: String) -> OutboxStore {
        uploadingOutbox(releaseId, fraction: 0.62)
    }

    @MainActor
    public static func uploadingOutbox(
        _ releaseId: String,
        fraction: Double
    ) -> OutboxStore {
        OutboxStore(
            uploadsPaused: false,
            releaseProgress: .releaseUploads(
                holding: [
                    releaseId: BridgeReleaseUploadTransfer(
                        bar: BridgeUploadBar(
                            bytesDone: UInt64(902_000_000 * fraction),
                            bytesTotal: 902_000_000,
                            fraction: fraction
                        ),
                        throughputBps: 6_400_000
                    )
                ]
            )
        )
    }

    /// A track as the album panel lists it.
    public static func browseTrack(
        _ id: String,
        _ title: String,
        position: String,
        minutes: UInt32,
        seconds: UInt32
    ) -> BridgeTrack {
        PreviewData.previewBridgeTrack(
            id: id,
            title: title,
            position: position,
            durationMs: UInt64(minutes * 60 + seconds) * 1000
        )
    }

    static func artistSummary(
        _ name: String,
        albums: UInt64
    ) -> BridgeArtistSummary {
        BridgeArtistSummary(
            personId: name,
            name: name,
            countLine: BridgeCountLabel(
                key: "core.library.album_count",
                count: albums
            ),
            image: cover(name)
        )
    }

    /// The four images the lightbox's strip lists.
    public static let lightboxImages = [
        "Low Tide Hours", "Low Tide Hours back", "Low Tide Hours disc",
        "Low Tide Hours booklet",
    ]

    /// The names the lightbox shows for its four images, in the strip's order.
    private static let lightboxNames = [
        "cover.jpg", "back.jpg", "disc.jpg", "booklet.jpg",
    ]

    public static func lightboxItems() -> [GalleryPicture] {
        zip(lightboxImages, lightboxNames)
            .map { image, name in
                GalleryPicture(
                    id: .file(fileId: name),
                    image: .libraryImage(cover(image)),
                    label: name,
                    countLine: nil,
                    choice: .offered(selection: .releaseImage(fileId: name)),
                    sourceLabel: "Your files"
                )
            }
    }

    /// The lightbox's four images as one group, *Your files*.
    public static func lightboxGroups() -> [LightboxGroup<GalleryPicture>] {
        [LightboxGroup(title: "Your files", items: lightboxItems())]
    }

    public static func playlistSummary(
        owner: String,
        sharing: BridgeSharing,
        yours: Bool
    ) -> BridgePlaylistSummary {
        BridgePlaylistSummary(
            card: BridgePlaylistCard(
                id: "playlist-late-night",
                name: "Harbor evenings",
                sharing: sharing,
                trackCount: BridgeCountLabel(
                    key: "core.library.track_count",
                    count: 12
                ),
                cover: .grid(
                    covers: [
                        cover("Low Tide Hours"), cover("Paper Lanterns"),
                        cover("Glass Harbor"), cover("Copper Sky"),
                    ]
                )
            ),
            owner: BridgeMemberRef(
                member: "person-\(owner)",
                name: owner,
                initials: String(owner.prefix(1)),
                avatarVersion: nil
            ),
            yours: yours,
            headerSharing: yours ? sharing : nil,
            totalDuration: .minutesOnly(minutes: 54)
        )
    }

    /// Storage signing this Mac out, which sync reports as its failure.
    static let syncRefused = BridgeError.Diagnostic(
        category: .signedOut(provider: .dropbox),
        detail: "Dropbox answered 401: expired_access_token"
    )

    /// The store the Activity panel and button read: `activity`, the bars of
    /// its lines at `bars`, and the failure to read it when `readError`.
    @MainActor
    static func activityStore(
        _ activity: ActivityShot?,
        bars: [BridgeActivityLine: Double] = [:],
        readError: (any Error)? = nil
    ) -> SyncActivityStore {
        let store = SyncActivityStore(
            indicator: activity?.indicator,
            syncing: activity?.syncing ?? false,
            uploads: activity?.uploads,
            pins: activity?.pins,
            movingToThisDevice: activity?.movingToThisDevice,
            metadata: activity?.metadata,
            bars: .activityBars(holding: bars)
        )
        if let readError {
            store.fail(readError, in: .indicator)
        }
        return store
    }

    /// What the title bar's activity button reads while bytes move, while a
    /// problem is listed and while a queue is held: the button's scenes and
    /// the title bar's draw the same three.
    static let movingActivity = ActivityShot(
        moving: true,
        held: false,
        failure: nil,
        syncing: true,
        uploads: nil,
        pins: nil,
        movingToThisDevice: nil
    )

    static let attentionActivity = ActivityShot(
        moving: false,
        held: false,
        failure: syncRefused,
        syncing: false,
        uploads: nil,
        pins: nil,
        movingToThisDevice: nil
    )

    static let pausedActivity = ActivityShot(
        moving: false,
        held: true,
        failure: nil,
        syncing: false,
        uploads: nil,
        pins: BridgeDownloadQueueActivity(
            batch: BridgeTransferBatch(done: 1, total: 3),
            wait: .transfer(wait: .paused),
            paused: true
        ),
        movingToThisDevice: nil
    )

    /// What the import views read from the environment, with the stand-ins
    /// the other import shots use.
    public static func importStores<Content: View>(
        _ content: Content,
        syncs: Bool = false
    ) -> some View {
        content
            .environment(ImportStore())
            .importPreviewStores(syncs: syncs)
    }

    /// One track of the mapping table: the file it plays from, its title
    /// and the position core numbers it by. `artist` is the artist cell the
    /// row draws, by default the album's artists. `listedSeconds` is the length
    /// the source lists when it differs from the audio's.
    public static func mappingTrack(
        file: String,
        position: String,
        title: String,
        seconds: UInt64,
        listedSeconds: UInt64? = nil,
        artist: BridgeTrackArtistDisplay = .albumArtist
    ) -> BridgeTrackTableRow {
        BridgeTrackTableRow(
            track: BridgeRawTrackEdit(
                id: "component-\(file)",
                title: title,
                file: .standalone(fileId: file)
            ),
            source: .file(name: file),
            audition: PreviewData.wholeFile(file),
            position: position,
            length: BridgeDurationClock.length(ms: seconds * 1_000),
            listedLength: listedSeconds.map {
                BridgeDurationClock.length(ms: $0 * 1_000)
            },
            artist: artist,
            artistEditable: true
        )
    }

    public static func previewTarget(_ name: String) -> BridgePreviewTarget {
        BridgePreviewTarget(
            path: Data(name.utf8),
            name: name,
            startSample: 0,
            endSample: nil
        )
    }

    /// The pictures of the tiles and the preview: every image file is the
    /// release's cover.
    public static func coverImages() -> ImageStore {
        ImageStore(
            fetchLibraryImageBytes: { image, _ in
                try BoardArtwork.data(named: image.id)
            },
            fetchReleaseImageBytes: { _, _, _ in
                try BoardArtwork.data(named: "Low Tide Hours")
            },
            fetchRemoteImage: { image, _ in
                try BoardArtwork.scanData(
                    named: image.url,
                    of: "Low Tide Hours"
                )
            }
        )
    }

    /// The gallery's picture for the image file `name` of the release; the
    /// release's cover when `isCover`; the release's booklet spread when
    /// `spread`, and with `countLine` under its name.
    public static func coverPicture(
        _ name: String,
        isCover: Bool = false,
        spread: Bool = false,
        countLine: String? = nil
    ) -> GalleryPicture {
        GalleryPicture(
            id: .file(fileId: name),
            image: spread
                ? .libraryImage(cover("Low Tide Hours booklet"))
                : .releaseImage(
                    releaseId: "rel-board-0",
                    source: .releaseFile(fileId: name)
                ),
            label: name,
            countLine: countLine,
            choice: isCover
                ? .cover : .offered(selection: .releaseImage(fileId: name)),
            sourceLabel: "Your files"
        )
    }

    /// A draft that names nothing yet.
    public static func blankEdit() -> BridgeRawReleaseEdit {
        PreviewData.blankDraft()
    }

    /// Mara Quill as a credit the library has no artist for, as the
    /// pane's read answers the field: the artist is new.
    public static let newArtists = BridgeArtistField(
        standing: .new,
        credits: [
            BridgeStandingCredit(
                credited: PreviewData.artistCredit("Mara Quill"),
                standing: .new(suggested: nil)
            )
        ]
    )

    /// The library album the records name.
    public static let libraryAlbum = BridgeDraftAlbum.named(
        albumId: "album-low-tide-hours",
        line: .titleAndPeople(
            title: "Low Tide Hours",
            artistLine: .named("Mara Quill")
        )
    )

    public static let inertAlbumActions = DraftAlbumActions(
        pick: { _ in },
        search: { _ in .fixed([]) }
    )

    public static func artistSearch() -> ArtistSearchOpener {
        PreviewData.artistAssignmentsLibrary().artistSearch
    }

    public static func pressing(
        label: String = "Harbor Records",
        catalog: String = "HR-1042",
        barcode: String? = nil,
        packaging: BridgePackaging? = nil,
        details: [BridgeDiscogsDetail] = []
    ) -> BridgeRawPressingEdit {
        BridgeRawPressingEdit(
            year: "1992",
            labels: [
                .alone(name: label, catalogNumber: catalog)
            ],
            barcodes: barcode.map { [.alone($0)] } ?? [],
            facts: PreviewData.pressingFacts(
                country: "US",
                media: PreviewData.media(.cd),
                status: .official,
                packaging: packaging,
                discogsDetails: details
            )
        )
    }

    /// The id a catalog gives its record of the pressing `releaseId`.
    public static func recordId(
        _ releaseId: String,
        _ catalog: BridgeLookupCatalog
    ) -> String {
        "\(releaseId)-\(catalog == .musicBrainz ? "mb" : "discogs")"
    }

    /// The record `source` holds of the pressing `releaseId`.
    public static func record(
        _ source: BridgeLookupCatalog,
        releaseId: String,
        year: Int32?,
        facts: BridgePressingFacts,
        barcode: String?
    ) -> BridgeMetadataResult {
        BridgeMetadataResult(
            source: source,
            releaseId: recordId(releaseId, source),
            year: year,
            facts: facts,
            barcodes: barcode.map { [$0] } ?? [],
            sourceGroupId: "component-low-tide-hours"
        )
    }

    /// What picking the pressing `releaseId` links the folder to.
    public static func pick(
        _ releaseId: String,
        _ source: BridgeLookupCatalog
    ) -> BridgePressingLink {
        BridgePressingLink(
            record: BridgeLookupRef(
                catalog: source,
                key: recordId(releaseId, source)
            ),
            partners: []
        )
    }

    /// A pressing of Low Tide Hours as the catalogs `sources` list it, whose
    /// records agree: its year, Harbor Records and the catalog number, in
    /// the format `facts` states.
    public static func pressing(
        releaseId: String,
        year: Int32?,
        label: String = "Harbor Records",
        catalog: String?,
        facts: BridgePressingFacts,
        sources: [BridgeLookupCatalog],
        barcode: String? = nil,
        chosen: Bool = false,
        inLibrary: Bool = false,
        agreements: BridgeAgreements? = nil
    ) -> BridgePressing {
        BridgePressing(
            releases: sources.map {
                record(
                    $0,
                    releaseId: releaseId,
                    year: year,
                    facts: facts,
                    barcode: barcode
                )
            },
            labels: [
                BridgeEditionLabel(
                    name: label,
                    catalogNumbers: catalog.map { [$0] } ?? []
                )
            ],
            pick: pick(releaseId, sources[0]),
            chosen: chosen,
            inLibrary: inLibrary,
            agreements: agreements
        )
    }

    /// The 1992 CD, which both catalogs list and the folder's Disc ID and
    /// barcode agree with.
    public static func cdPressing(
        chosen: Bool = false,
        inLibrary: Bool = false,
        barcode: String? = "0 41234 56789 2",
        details: [BridgeDiscogsDetail] = [],
        agreements: BridgeAgreements? = nil
    ) -> BridgePressing {
        pressing(
            releaseId: "hr-1042",
            year: 1992,
            catalog: "HR-1042",
            facts: PreviewData.pressingFacts(
                country: "US",
                media: PreviewData.media(.cd),
                discogsDetails: details
            ),
            sources: [.musicBrainz, .discogs],
            barcode: barcode,
            chosen: chosen,
            inLibrary: inLibrary,
            agreements: agreements
        )
    }

    /// A pressing the folder's own text agrees with in nothing but, where
    /// given, the notes of its records.
    public static func agreesInNothing(
        notes: [BridgeTextStatement]? = nil
    ) -> BridgeAgreements {
        BridgeAgreements(
            discId: false,
            barcode: false,
            catalog: false,
            label: false,
            year: false,
            country: false,
            notes: notes
        )
    }

    /// What the folder's own text agrees with about a pressing.
    public static func agreements(
        catalog: Bool = false,
        notes: [BridgeTextStatement]? = nil
    ) -> BridgeAgreements {
        BridgeAgreements(
            discId: true,
            barcode: true,
            catalog: catalog,
            label: false,
            year: false,
            country: false,
            notes: notes
        )
    }

    public static let sampleBarcode = "0 41234 56789 2"

    /// The album's cover, which the catalog serves under the title `name`.
    static func lowTideHoursCover(named name: String = "Low Tide Hours")
        -> BridgeRemoteCover
    {
        let image = BridgeRemoteImageSet(
            url: "\(BoardRemoteCover.imageHost)\(name).jpg",
            downscaled: []
        )
        return BridgeRemoteCover(
            image: image,
            sourceName: "Cover Art Archive",
            label: .lead(releaseGroup: true, pictureType: .front)
        )
    }

    /// Low Tide Hours by Mara Quill on Harbor Records, as the catalogs
    /// `sources` list it, with `pressings` under it, and the Discogs data
    /// notice under those where `discogsPage` names its page.
    public static func lowTideHoursGroup(
        titles: [String] = ["Low Tide Hours"],
        sources: [BridgeCatalog] = [.musicBrainz, .discogs],
        pressings: [BridgePressing] = [],
        discogsPage: URL? = nil
    ) -> ReleaseGroup {
        ReleaseGroup(
            bridge: BridgeReleaseGroup(
                id: "component-low-tide-hours",
                titles: titles,
                artists: [.named("Mara Quill")],
                coverArt: lowTideHoursCover(
                    named: titles.joined(separator: " / ")
                ),
                sources: sources.map {
                    BridgeReleaseGroupSource(
                        source: $0,
                        groupUrl: PreviewData.web(
                            $0 == .musicBrainz
                                ? "https://musicbrainz.org/release-group/component-low-tide-hours"
                                : "https://www.discogs.com/master/component-low-tide-hours"
                        ),
                        albumLinksUnread: false
                    )
                },
                sections: [
                    BridgePressingSection(
                        album: nil,
                        pressings: pressings,
                        narrowedOut: [],
                        offersRows: !pressings.isEmpty,
                        discogsPage: discogsPage,
                        discogsPageWithNarrowedOut: discogsPage
                    )
                ],
                offersRows: !pressings.isEmpty
            ),
            reportingTo: .recording()
        )
    }

    /// The preview's wide column.
    public static let wideColumn: CGFloat = 842

    /// What the list's column shows beyond its two rows: the text typed and
    /// the count it narrows to, the work that runs, and the filter that is
    /// on.
    public struct ColumnState {
        var tab: BridgeTriageTab = .pending
        var typed = ""
        var narrowed: BridgeNarrowedCount?
        var identifying = false
        var importing = false
        var scanning = false
        var filtered = false
        var items: () throws -> [BridgeImportListItem] = {
            Array(
                PreviewData.lookupItems(
                    images: try PreviewData.LookupBoardImages()
                )
                .prefix(2)
            )
        }
    }

    public static let columnCounts = BridgeTriageTabCounts(
        pending: 14,
        done: 31,
        skipped: 2
    )

    /// The store the column reads: a watched folder, and the work `state`
    /// says runs.
    @MainActor
    public static func columnStore(_ state: ColumnState) -> ImportStore {
        // A scan has read 3 of the 10 folders it listed.
        let store = ImportStore(
            folderScanShares: .folderScanShares(
                holding: state.scanning ? [Data(): 0.3] : [:]
            )
        )
        store.applySummary(
            PreviewData.importQueueSummary(
                hasWatchedFolders: true,
                hasGroups: false
            )
        )
        if state.identifying {
            store.identificationProgress = IdentificationProgress(
                identified: 4,
                total: 10,
                fraction: 0.4
            )
        }
        if state.importing {
            store.importsInFlight = 2
        }
        if state.scanning {
            store.applyFolderScans(
                BridgeFolderScans(
                    statuses: [],
                    hasProblem: false,
                    scanning: true
                )
            )
        }
        return store
    }

    public static func coverStore() -> ImageStore {
        ImageStore(
            fetchLibraryImageBytes: { image, _ in
                try BoardArtwork.data(named: image.id)
            },
            fetchCatalogCover: { try BoardArtwork.data(named: $0) }
        )
    }

    public static func castReceiver(
        _ name: String,
        _ kind: BridgeRendererKind,
        takesVolume: Bool = true
    ) -> BridgeCastReceiver {
        BridgeCastReceiver(
            id: name,
            name: name,
            kind: kind,
            model: nil,
            address: "192.168.1.41",
            takesVolume: takesVolume
        )
    }

    public static func storageState(
        _ id: String,
        _ state: BridgeReleaseStorageState
    ) -> ShotScene {
        component(id, height: 40) {
            MacStorageState(state: state)
        }
    }

    public static let moveFailure = BridgeError.Diagnostic(
        category: .network,
        detail: "The network connection was lost."
    )

    /// A file of a release, named `name`: audio when it has an `audio`
    /// format, else the `kind` it names.
    public static func releaseFile(
        _ name: String,
        audio: BridgeAudioFormat? = nil,
        size: UInt64,
        kind: BridgeFileKind? = nil,
        contentType: String = "application/octet-stream"
    ) -> BridgeFile {
        BridgeFile(
            id: name,
            originalFilename: name,
            name: name,
            folder: nil,
            kind: kind ?? (audio == nil ? .other : .audio(format: "FLAC")),
            fileSize: size,
            contentType: contentType,
            isImage: false,
            audioFormat: audio
        )
    }

    public static let leavingLibrary = BridgeClosingProgress(
        step: .leavingLibrary,
        key: "core.library.closing_step.leaving_library",
        fraction: nil
    )

    /// Home music's open failing, in a way a reset can fix.
    public static let homeMusicOpenFailure = LoadError(
        .libraryOpen(libraryId: PreviewData.homeMusic.id, resetFrom: .cloud),
        PreviewData.displayErrorWithDetail
    )

    /// A library whose name bae cannot read, as the boards draw it: its
    /// store id under the fixed title.
    public static let unreadableLibrary = BridgeLibrary(
        id: "6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
        name: nil,
        path: "/Users/preview/Music/bae/6f1c2a9e-4b7d-4e21-9a0c-3d5e8b2f7c14",
        state: .nameUnreadable,
        isActive: false,
        offersOpen: false
    )
}

/// A Storage Manager list read from `store` and drawn by `content` once its
/// first rows land, as the window does.
struct ShotStorageList<Content: View>: View {
    let store: StorageManagerStore
    @ViewBuilder
    let content: @MainActor (StorageManagerStore, StorageList) -> Content

    var body: some View {
        Group {
            if let list = store.list {
                content(store, list)
            }
        }
        .task {
            store.update(
                filter: .all,
                sort: BridgeStorageSort(
                    field: .albumTitle,
                    direction: .ascending
                ),
                search: ""
            )
        }
    }
}

extension View {
    /// The stores a transfer line's pause button reads.
    func transferLineStores() -> some View {
        environment(Sync.stub())
            .environment(Downloads.stub())
            .environment(Outputs.stub())
            .environment(UiStore())
    }
}

/// What the Activity panel and button read in a shot, as the store's reads
/// hold it: the indicator's values and each transfer line.
struct ActivityShot {
    let moving: Bool
    let held: Bool
    let failure: BridgeError?
    let syncing: Bool
    let uploads: BridgeUploadQueueActivity?
    let pins: BridgeDownloadQueueActivity?
    let movingToThisDevice: BridgeDownloadQueueActivity?
    var metadata: BridgeMetadataActivity?

    var indicator: BridgeSyncIndicator {
        BridgeSyncIndicator(
            ring: moving ? .fills(line: .uploading) : nil,
            held: held,
            metadataWaiting: metadata?.wait != nil,
            failure: failure,
            fullDisk: nil
        )
    }
}
