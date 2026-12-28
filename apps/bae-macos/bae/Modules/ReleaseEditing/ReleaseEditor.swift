import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import MacServices
import os.log

private let logger = Logger.bae("ReleaseEditor")

/// How an album picker follows the library albums a text finds: one live
/// read for each text, of the albums library search lists for it, which core
/// reads again after each write that changes them.
public typealias AlbumSearchOpener =
    @Sendable (_ text: String) -> PulledValues<[BridgeAlbumSearchResult]>

/// The releases core refused to move to the cloud, as their alert shows them.
private struct RefusedUploads: Error, LocalizedFailure {
    let shown: DisplayError

    var localizedLine: String? { shown.line }
    var shownDetail: String? { shown.detail }
    var retryRuledOut: Bool { !shown.offersRetry }
    var isBug: Bool { shown.isBug }
}

/// Release-level mutations and the cover lookups the editor needs.
/// Covers cover changes, pinning, deleting a release, opening a release editor's form (whose
/// commands change it, apply a catalog, pick its album and save it), the
/// search of the library's albums its album picker follows,
/// reading one of a release's documents, and the lookups of the covers the
/// catalogs offer a release's or a candidate's picker.
@MainActor
public final class ReleaseEditor: Observable {
    private let writeCover:
        @Sendable (
            _ releaseId: String, _ selection: BridgeCoverSelection
        ) async throws -> Void
    /// The cover saves, one release's one at a time.
    private let coverWrites = KeyedSerialCommands<String>()
    /// The fake library's counter for the cover saves that wait their turn.
    private let unanswered: UnansweredCount?
    private let moveReleasesToCloudAction:
        @Sendable (_ releaseIds: [String]) async throws ->
            BridgeUploadReleasesOutcome
    /// Queue the releases to move to This Mac into a folder of their own each
    /// below `folder`.
    public let moveReleasesToThisDevice:
        @Sendable (_ releaseIds: [String], _ folder: URL) async throws -> Void
    /// Delete the release, and answer whether its album went with it.
    public let deleteRelease:
        @Sendable (_ releaseId: String) async throws -> Bool
    /// Open a form of the caller's own on a release: the release's values
    /// as the library holds them, the draft read that follows the form, and
    /// the form's commands.
    public let openReleaseEdit:
        @Sendable (_ releaseId: String) async throws -> OpenedReleaseEdit
    /// The text of the release's document `fileId`, decoded by core.
    let readReleaseDocument:
        @Sendable (_ releaseId: String, _ fileId: String) async throws ->
            String
    /// Look up what the catalogs the candidate links to offer its cover
    /// picker, which core stores for the open picker's live read.
    public let refreshCandidateCovers:
        @Sendable (_ candidateKey: Data) async throws -> Void
    /// Look up what the catalogs offer the release's cover picker, which core
    /// stores for the open picker's live read.
    public let refreshReleaseCovers:
        @Sendable (_ releaseId: String) async throws -> Void
    /// Opens the live read of a release's gallery, which shows nothing until a
    /// request names the release.
    public let releaseGallery:
        @Sendable () -> KeyedDetailQuery<
            BridgeReleaseGallery, GalleryRequest<String>
        >
    /// A new apply of a catalog release and its steps, for the editor to
    /// name what it waits on; `nil` where no bridge is behind the editor.
    let catalogApply: @Sendable () -> (any CatalogApplySource)?
    /// A new save of a form and its wait on a busy MusicBrainz; `nil` where
    /// no bridge is behind the editor.
    let releaseSave: @Sendable () -> (any ReleaseSaveSource)?
    /// Opens the live read of the albums that match an album picker's text;
    /// each text gets its own read.
    public let albumSearch: AlbumSearchOpener

    public init(
        changeCover:
            @escaping @Sendable (String, BridgeCoverSelection)
            async throws -> Void = { _, _ in },
        moveReleasesToCloud:
            @escaping @Sendable ([String]) async throws ->
            BridgeUploadReleasesOutcome =
            { _ in throw StubError.notImplemented },
        moveReleasesToThisDevice:
            @escaping @Sendable ([String], URL) async throws -> Void = {
                _,
                _ in
            },
        deleteRelease: @escaping @Sendable (String) async throws -> Bool = {
            _ in throw StubError.notImplemented
        },
        openReleaseEdit:
            @escaping @Sendable (String) async throws -> OpenedReleaseEdit =
            { _ in throw StubError.notImplemented },
        readReleaseDocument:
            @escaping @Sendable (String, String) async throws -> String = {
                _,
                _ in throw StubError.notImplemented
            },
        refreshCandidateCovers:
            @escaping @Sendable (Data) async throws -> Void = { _ in },
        refreshReleaseCovers:
            @escaping @Sendable (String) async throws -> Void = { _ in },
        releaseGallery:
            @escaping @Sendable () -> KeyedDetailQuery<
                BridgeReleaseGallery, GalleryRequest<String>
            > = {
                fatalError("The release editor's gallery is not installed")
            },
        catalogApply: @escaping @Sendable () -> (any CatalogApplySource)? = {
            nil
        },
        releaseSave: @escaping @Sendable () -> (any ReleaseSaveSource)? = {
            nil
        },
        albumSearch: @escaping AlbumSearchOpener = { _ in
            fatalError("the release editor's album search is not installed")
        },
        unanswered: UnansweredCount? = nil
    ) {
        writeCover = changeCover
        self.unanswered = unanswered
        moveReleasesToCloudAction = moveReleasesToCloud
        self.moveReleasesToThisDevice = moveReleasesToThisDevice
        self.deleteRelease = deleteRelease
        self.openReleaseEdit = openReleaseEdit
        self.readReleaseDocument = readReleaseDocument
        self.refreshCandidateCovers = refreshCandidateCovers
        self.refreshReleaseCovers = refreshReleaseCovers
        self.releaseGallery = releaseGallery
        self.catalogApply = catalogApply
        self.releaseSave = releaseSave
        self.albumSearch = albumSearch
    }

    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    ) {
        self.init(
            changeCover: {
                try await handle.albums()
                    .changeCover(
                        releaseId: $0,
                        selection: $1
                    )
            },
            moveReleasesToCloud: {
                try await handle.transfers().uploadReleases(releaseIds: $0)
            },
            moveReleasesToThisDevice: {
                let queued = try await handle.transfers()
                    .moveReleasesToThisDevice(
                        releaseIds: $0,
                        folder: $1.pathBytes
                    )
                if queued.isEmpty { throw StorageActionDidNothing() }
            },
            deleteRelease: {
                try await handle.albums().deleteRelease(releaseId: $0)
            },
            openReleaseEdit: {
                try await Self.openEdit(
                    handle,
                    unanswered: unanswered,
                    releaseId: $0,
                    bugReporter: bugReporter
                )
            },
            readReleaseDocument: {
                try await handle.albums()
                    .readReleaseDocument(releaseId: $0, fileId: $1)
            },
            refreshCandidateCovers: {
                try await handle.import()
                    .refreshCandidateCovers(candidateKey: $0)
            },
            refreshReleaseCovers: {
                try await handle.import().refreshReleaseCovers(releaseId: $0)
            },
            releaseGallery: {
                KeyedDetailQuery(
                    handle.albums().subscribeReleaseGallery(),
                    unanswered: unanswered
                )
            },
            catalogApply: {
                let editing = handle.editing()
                return BridgedCatalogApply(
                    editing.catalogApply(),
                    unanswered: unanswered
                ) {
                    editing.subscribeCatalogApplyStep(apply: $0)
                }
            },
            releaseSave: Self.releaseSave(handle, unanswered),
            albumSearch: Self.albumSearch(handle, unanswered, bugReporter),
            unanswered: unanswered
        )
    }

    /// Opens, through `handle`, the live read of the albums each text the
    /// person types into an album picker finds: every album library search
    /// lists for it, as many as core's result limit allows.
    private static func albumSearch(
        _ handle: any AppHandleProtocol,
        _ unanswered: UnansweredCount?,
        _ bugReporter: BugReports
    ) -> AlbumSearchOpener {
        { text in
            PulledValues(
                handle.subscribeListPage(
                    list: .searchAlbums(query: text),
                    offset: 0,
                    limit: .max
                ),
                unanswered: unanswered
            ) { rows in
                var found: [BridgeAlbumSearchResult]?
                if case .searchAlbums(let albums) = rows { found = albums }
                return try bugReporter.ownListAnswer(
                    found,
                    operation: "Read the album search"
                )
            }
        }
    }

    /// A form of the caller's own on the release, read from `handle`'s
    /// editing calls, the draft read that follows it, and the commands it
    /// takes.
    private static func openEdit(
        _ handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        releaseId: String,
        bugReporter: BugReports
    ) async throws -> OpenedReleaseEdit {
        let editing = handle.editing()
        let opened = try await editing.openReleaseEdit(releaseId: releaseId)
        // A caller that canceled while core read the release takes no form,
        // so it opens none of the form's live reads.
        try Task.checkCancellation()
        let form = HeldReleaseEditForm(
            form: opened,
            parts: HeldReleaseEditParts(editing, unanswered: unanswered),
            editing: editing,
            bugReporter: bugReporter
        )
        try form.showParts()
        return OpenedReleaseEdit(
            values: form.values,
            facts: form.facts(),
            parts: form.parts.reads,
            form: ReleaseEditFormCommands(sendingTo: form),
            unanswered: unanswered
        )
    }

    /// Save `selection` as the release's cover. A save can download the
    /// picture from its catalog while another is asked for, so one release's
    /// saves reach core one at a time, in the order the person made them.
    public func changeCover(
        _ releaseId: String,
        _ selection: BridgeCoverSelection
    ) async throws {
        let writeCover = writeCover
        try await coverWrites[releaseId]
            .perform(counting: unanswered) {
                try await writeCover(releaseId, selection)
            }
    }

    /// The commands a release editor sends core beyond its form.
    public func editCommands() -> ReleaseEditCommands {
        ReleaseEditCommands(
            open: openReleaseEdit,
            albumSearch: albumSearch,
            catalogApply: catalogApply,
            releaseSave: releaseSave
        )
    }

    /// Move Local releases to Cloud. While core admits each, its row reads
    /// the transfer running; once admitted, its files waiting in the queue.
    /// When core refuses releases, throws `RefusedUploads`, whose alert names
    /// each by its album and says why. When no release offered the move any
    /// longer, throws `StorageActionDidNothing`.
    public func moveReleasesToCloud(_ releaseIds: [String]) async throws {
        let outcome = try await moveReleasesToCloudAction(releaseIds)
        if outcome.releaseIds.isEmpty && outcome.refusals.isEmpty {
            throw StorageActionDidNothing()
        }
        let shown = outcome.refusals.compactMap { refusal -> DisplayError? in
            guard let error = DisplayError(refusal.error) else { return nil }
            guard let title = refusal.albumTitle else { return error }
            return error.addingContext(title)
        }
        if let joined = DisplayError.joining(shown) {
            throw RefusedUploads(shown: joined)
        }
    }

    public func moveReleaseToCloud(_ releaseId: String) async throws {
        try await moveReleasesToCloud([releaseId])
    }

    #if DEBUG
        // periphery:ignore
        static func stub() -> ReleaseEditor {
            ReleaseEditor()
        }
    #endif
}

extension ReleaseEditor {
    /// Makes, through `handle`'s editing calls, a new save of a form and the
    /// read of its wait.
    private static func releaseSave(
        _ handle: any AppHandleProtocol,
        _ unanswered: UnansweredCount?
    ) -> @Sendable () -> (any ReleaseSaveSource)? {
        {
            let editing = handle.editing()
            return BridgedReleaseSave(
                editing.releaseSave(),
                unanswered: unanswered
            ) {
                editing.subscribeReleaseSaveWait(save: $0)
            }
        }
    }
}

/// The subscriptions of one release editor's parts, each reading the form the
/// editor holds.
@MainActor
final class HeldReleaseEditParts {
    private let head: ReleaseEditHeadSubscription
    private let albumArtists: ReleaseEditAlbumArtistsSubscription
    private let tracks: ReleaseEditTracksSubscription
    private let files: ReleaseEditFilesSubscription
    private let images: ReleaseEditImagesSubscription
    private let filedAlbum: ReleaseEditFiledAlbumSubscription
    private let filesToRead: ReleaseEditFilesToReadSubscription
    private let unanswered: UnansweredCount?

    init(_ editing: any BridgeEditingProtocol, unanswered: UnansweredCount?) {
        self.unanswered = unanswered
        head = editing.subscribeReleaseEditHead()
        albumArtists = editing.subscribeReleaseEditAlbumArtists()
        tracks = editing.subscribeReleaseEditTracks()
        files = editing.subscribeReleaseEditFiles()
        images = editing.subscribeReleaseEditImages()
        filedAlbum = editing.subscribeReleaseEditFiledAlbum()
        filesToRead = editing.subscribeReleaseEditFilesToRead()
    }

    /// The reads of the parts, for the editor to pull.
    var reads: ReleaseEditPartReads {
        ReleaseEditPartReads(
            head: PulledValues(head, unanswered: unanswered),
            albumArtists: PulledValues(albumArtists, unanswered: unanswered),
            tracks: PulledValues(tracks, unanswered: unanswered),
            files: PulledValues(files, unanswered: unanswered),
            images: PulledValues(images, unanswered: unanswered),
            filedAlbum: PulledValues(filedAlbum, unanswered: unanswered),
            filesToRead: PulledValues(filesToRead, unanswered: unanswered)
        )
    }

    /// Returns once the editor has taken what each part shows of the form
    /// shown last.
    func formDelivered() async throws {
        try await head.formDelivered()
        try await albumArtists.formDelivered()
        try await tracks.formDelivered()
        try await files.formDelivered()
        try await images.formDelivered()
        try await filedAlbum.formDelivered()
        try await filesToRead.formDelivered()
    }

    /// Point every part's read at `form`.
    func show(_ form: BridgeReleaseEditForm) throws {
        try head.setForm(form: form)
        try albumArtists.setForm(form: form)
        try tracks.setForm(form: form)
        try files.setForm(form: form)
        try images.setForm(form: form)
        try filedAlbum.setForm(form: form)
        try filesToRead.setForm(form: form)
    }
}

/// The form one release editor holds, as core gave it, and the reads of its
/// parts that follow it. Core keeps no form: each change replaces the form
/// held here and sets it on the reads, and an apply, a save or a Cancel hands
/// core the form and holds the form core returns. Each command that can
/// change the form's values returns them, for the editor to draw.
@MainActor
final class HeldReleaseEditForm {
    private var form: BridgeReleaseEditForm
    let parts: HeldReleaseEditParts
    private let editing: any BridgeEditingProtocol
    private let bugReporter: BugReports

    init(
        form: BridgeReleaseEditForm,
        parts: HeldReleaseEditParts,
        editing: any BridgeEditingProtocol,
        bugReporter: BugReports
    ) {
        self.form = form
        self.parts = parts
        self.editing = editing
        self.bugReporter = bugReporter
    }

    /// The values of the form held now.
    var values: BridgeRawReleaseEdit {
        form.edit()
    }

    /// What the form held now answers on its own.
    func facts() -> ReleaseFormFacts {
        ReleaseFormFacts(
            changed: form.changed(),
            invalid: form.invalid(),
            pressingOffers: form.pressingOffers()
        )
    }

    /// Point the reads of the parts at the form held now.
    func showParts() throws {
        try parts.show(form)
    }

    /// Hold the form `next` makes of the one held now; returns its values.
    func change(
        _ next:
            @Sendable (BridgeReleaseEditForm) throws -> BridgeReleaseEditForm
    ) throws -> BridgeRawReleaseEdit {
        form = try next(form)
        try showParts()
        return values
    }

    func setSheetPlace(_ sheet: String, place: BridgeSheetPlace) throws {
        do {
            _ = try change {
                try $0.withSheetPlace(sheetFileId: sheet, place: place)
            }
        }
        catch {
            if case .Diagnostic(.internal, _, _) = error as? BridgeError {
                logger.reportBug(
                    operation: "pick a CUE sheet's place",
                    detail: AppBug(
                        "picking a CUE sheet's place failed",
                        error: error
                    ),
                    to: bugReporter
                )
            }
            throw error
        }
    }

    /// Hold the form with the catalog release `link` picks applied, each
    /// network read the apply waits on written to `apply`'s row; returns its
    /// values.
    func apply(link: BridgePressingLink, apply: BridgeCatalogApply?)
        async throws -> BridgeRawReleaseEdit
    {
        try await hold { [editing] form in
            try await editing.applyReleaseEditCatalog(
                form: form,
                link: link,
                apply: apply
            )
        }
    }

    /// Hold the form with what the release's own files say in place of its
    /// values; returns them.
    func applyFileTags() async throws -> BridgeRawReleaseEdit {
        try await hold { [editing] in
            try await editing.applyReleaseEditFileTags(form: $0)
        }
    }

    /// Hold the form with its metadata cleared; returns its values.
    func clear() async throws -> BridgeRawReleaseEdit {
        try await hold { [editing] in
            try await editing.clearReleaseEdit(form: $0)
        }
    }

    /// Save the form held now, then hold the form opened on what the save
    /// wrote; returns the album the release is on after the save and the
    /// values of that form. Core refuses the save, and writes nothing, when
    /// it deletes track data and `acceptsTrackDataLoss` is false. While the
    /// save looks people up, core writes its wait to `watched`'s row, and
    /// `watched` can stop it.
    func save(acceptsTrackDataLoss: Bool, watched: BridgeReleaseSave?)
        async throws -> SavedReleaseEdit
    {
        let saved = try await editing.saveReleaseEdit(
            form: form,
            acceptsTrackDataLoss: acceptsTrackDataLoss,
            save: watched
        )
        form = saved.form
        try showParts()
        return SavedReleaseEdit(albumId: saved.albumId, values: values)
    }

    /// Hold the form opened again on the release as the library holds it
    /// now, which drops every change; returns its values.
    func reopen() async throws -> BridgeRawReleaseEdit {
        try await hold { [editing] in
            try await editing.openReleaseEdit(releaseId: $0.releaseId())
        }
    }

    /// Hold the form core returns for the one held now, and point the reads
    /// of the parts at it; returns its values.
    private func hold(
        _ next: (BridgeReleaseEditForm) async throws -> BridgeReleaseEditForm
    ) async throws -> BridgeRawReleaseEdit {
        form = try await next(form)
        try showParts()
        return values
    }
}
