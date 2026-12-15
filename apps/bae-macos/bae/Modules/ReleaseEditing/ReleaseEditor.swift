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

/// Release-level mutations and the cover lookups the editor needs.
/// Covers cover changes, pinning, deleting a release, opening a release editor's form (whose
/// commands change it, apply a catalog, pick its album and save it), the
/// search of the library's albums its album picker follows,
/// reading one of a release's documents, and the lookups of the covers the
/// catalogs offer a release's or a candidate's picker.
@MainActor
public final class ReleaseEditor: Observable {
    let changeCover:
        @Sendable (
            _ releaseId: String, _ selection: BridgeCoverSelection
        ) async throws -> Void
    private let moveReleasesToCloudAction:
        @Sendable (_ releaseIds: [String]) async throws ->
            BridgeUploadReleasesOutcome
    /// Queue the releases to move to This Mac into a folder of their own each
    /// below `folder`.
    public let moveReleasesToThisDevice:
        @Sendable (_ releaseIds: [String], _ folder: URL) async throws -> Void
    public let deleteRelease:
        @Sendable (_ releaseId: String) async throws -> Void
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
        deleteRelease: @escaping @Sendable (String) async throws -> Void = {
            _ in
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
        albumSearch: @escaping AlbumSearchOpener = { _ in
            fatalError("the release editor's album search is not installed")
        }
    ) {
        self.changeCover = changeCover
        moveReleasesToCloudAction = moveReleasesToCloud
        self.moveReleasesToThisDevice = moveReleasesToThisDevice
        self.deleteRelease = deleteRelease
        self.openReleaseEdit = openReleaseEdit
        self.readReleaseDocument = readReleaseDocument
        self.refreshCandidateCovers = refreshCandidateCovers
        self.refreshReleaseCovers = refreshReleaseCovers
        self.releaseGallery = releaseGallery
        self.catalogApply = catalogApply
        self.albumSearch = albumSearch
    }

    public convenience init(
        handle: any AppHandleProtocol,
        holding: HeldAnswers?,
        bugReporter: any BridgeBugReporter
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
                try await handle.transfers()
                    .moveReleasesToThisDevice(
                        releaseIds: $0,
                        folder: $1.pathBytes
                    )
            },
            deleteRelease: {
                try await handle.albums().deleteRelease(releaseId: $0)
            },
            openReleaseEdit: {
                try await Self.openEdit(
                    handle,
                    holding: holding,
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
                    holding: holding
                )
            },
            catalogApply: {
                let editing = handle.editing()
                return BridgedCatalogApply(
                    editing.catalogApply(),
                    holding: holding
                ) {
                    editing.subscribeCatalogApplyStep(apply: $0)
                }
            },
            albumSearch: Self.albumSearch(handle, holding: holding)
        )
    }

    /// Opens, through `handle`, the live read of the albums each text the
    /// person types into an album picker finds: every album library search
    /// lists for it, as many as core's result limit allows.
    private static func albumSearch(
        _ handle: any AppHandleProtocol,
        holding: HeldAnswers?
    ) -> AlbumSearchOpener {
        { text in
            PulledValues(
                handle.subscribeListPage(
                    list: .searchAlbums(query: text),
                    offset: 0,
                    limit: .max
                ),
                holding: holding
            ) { rows in
                guard case .searchAlbums(let rows) = rows else {
                    preconditionFailure(
                        "the album search delivered rows of another list"
                    )
                }
                return rows
            }
        }
    }

    /// A form of the caller's own on the release, read from `handle`'s
    /// editing calls, the draft read that follows it, and the commands it
    /// takes.
    private static func openEdit(
        _ handle: any AppHandleProtocol,
        holding: HeldAnswers?,
        releaseId: String,
        bugReporter: any BridgeBugReporter
    ) async throws -> OpenedReleaseEdit {
        let editing = handle.editing()
        let form = HeldReleaseEditForm(
            form: try await editing.openReleaseEdit(releaseId: releaseId),
            parts: HeldReleaseEditParts(editing, holding: holding),
            editing: editing,
            bugReporter: bugReporter
        )
        try form.showParts()
        return OpenedReleaseEdit(
            values: form.values,
            facts: form.facts(),
            parts: form.parts.reads,
            form: commands(for: form)
        )
    }

    /// The commands the editor sends to `form`.
    private static func commands(
        for form: HeldReleaseEditForm
    ) -> ReleaseEditFormCommands {
        ReleaseEditFormCommands(
            setField: { field, value in
                try await form.change {
                    $0.withField(field: field, value: value)
                }
            },
            setLabels: { labels in
                try await form.change { $0.withLabels(labels: labels) }
            },
            setBarcodes: { barcodes in
                try await form.change {
                    $0.withBarcodes(barcodes: barcodes)
                }
            },
            setPressingFact: { fact in
                try await form.change { $0.withPressingFact(fact: fact) }
            },
            setAlbumPeople: { assignments in
                try await form.change {
                    $0.withAlbumPeople(assignments: assignments)
                }
            },
            setTrack: { track in
                try await form.change { try $0.withTrack(track: track) }
            },
            apply: { try await form.apply(link: $0, apply: $1) },
            applyFileTags: { try await form.applyFileTags() },
            clear: { try await form.clear() },
            unlink: { _ = try await form.change { $0.unlinked() } },
            setAlbum: { pick in
                _ = try await form.change { $0.withAlbum(pick: pick) }
            },
            setSheetPlace: { sheet, place in
                try await form.setSheetPlace(sheet, place: place)
            },
            setSheetFile: { sheetFileId, fileReference, audioFileId in
                _ = try await form.change {
                    $0.withSheetFile(
                        sheetFileId: sheetFileId,
                        fileReference: fileReference,
                        audioFileId: audioFileId
                    )
                }
            },
            facts: { await form.facts() },
            cancel: { try await form.reopen() },
            save: { try await form.save(acceptsTrackDataLoss: $0) }
        )
    }

    /// The commands a release editor sends core beyond its form.
    public func editCommands() -> ReleaseEditCommands {
        ReleaseEditCommands(
            open: openReleaseEdit,
            albumSearch: albumSearch,
            catalogApply: catalogApply
        )
    }

    /// Move Local releases to Cloud. While core admits each, its row reads
    /// the transfer running; once admitted, its files waiting in the queue.
    public func moveReleasesToCloud(_ releaseIds: [String]) async throws {
        switch try await moveReleasesToCloudAction(releaseIds) {
        case .complete:
            return
        case .partial(_, let failure):
            throw failure.error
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
    private let holding: HeldAnswers?

    init(_ editing: any BridgeEditingProtocol, holding: HeldAnswers?) {
        self.holding = holding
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
            head: PulledValues(head, holding: holding),
            albumArtists: PulledValues(albumArtists, holding: holding),
            tracks: PulledValues(tracks, holding: holding),
            files: PulledValues(files, holding: holding),
            images: PulledValues(images, holding: holding),
            filedAlbum: PulledValues(filedAlbum, holding: holding),
            filesToRead: PulledValues(filesToRead, holding: holding)
        )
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
    private let bugReporter: any BridgeBugReporter

    init(
        form: BridgeReleaseEditForm,
        parts: HeldReleaseEditParts,
        editing: any BridgeEditingProtocol,
        bugReporter: any BridgeBugReporter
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
            if case .Diagnostic(.internal, let detail) = error as? BridgeError {
                logger.error(
                    "Picking a CUE sheet's place failed: \(detail)"
                )
                bugReporter
                    .report(
                        operation: "pick a CUE sheet's place",
                        detail: detail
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
    /// it deletes track data and `acceptsTrackDataLoss` is false.
    func save(acceptsTrackDataLoss: Bool) async throws -> SavedReleaseEdit {
        let saved = try await editing.saveReleaseEdit(
            form: form,
            acceptsTrackDataLoss: acceptsTrackDataLoss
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
