import BaeKit
import BaeKitStore
import BaeKitViews
import ImportConfirmation
import MacComponents
import MacServices
import SwiftUI

/// Which images the editor's Images section draws, and what a click on one
/// does.
public enum EditorImages {
    /// The images of the folder the release was imported from, as the scan
    /// read them, which open in the folder's lightbox.
    case folder([BridgeMappingImage]?, open: (String) -> Void)
    /// The images among the release's own files, which open in the Change
    /// cover sheet's lightbox.
    case release
}

/// The one release editor: a library release's cover, fields, album and
/// tracks, with the catalog search that applies a release onto them, laid
/// out as the import pane lays out a folder's draft. The library's Edit…
/// sheet and the import pane of an imported folder both show it.
public struct ReleaseEditorView: View {
    @CountsBody(ReleaseEditorView.self)
    private var countsBody

    let session: ReleaseMetadataEditSession
    /// What the catalog search names the release by.
    let displayName: String
    var onPlayTrack: ((String) -> Void)?
    /// The images the editor draws between the album row and the tracks.
    let images: EditorImages
    /// The save landed; receives the album the release is on after it.
    let onSaved: @MainActor @Sendable (String) -> Void

    public init(
        session: ReleaseMetadataEditSession,
        displayName: String,
        onPlayTrack: ((String) -> Void)? = nil,
        images: EditorImages,
        onSaved: @escaping @MainActor @Sendable (String) -> Void
    ) {
        self.session = session
        self.displayName = displayName
        self.onPlayTrack = onPlayTrack
        self.images = images
        self.onSaved = onSaved
    }

    /// The draft, or the catalog search opened on one of its sections.
    @State
    private var searchSection: FindOnlineSection?
    /// The cover picker's lightbox image as it loads.
    @State
    private var coverLightboxLoad = LightboxImageLoad()
    @State
    private var presence = ScreenPresence()
    @Environment(Importer.self)
    private var importer
    @Environment(ImportStore.self)
    private var importStore
    @Environment(ReleaseEditor.self)
    private var releaseEditor
    @Environment(UiStore.self)
    private var uiStore

    /// The key core runs the release's catalog search under.
    private var searchKey: Data {
        bridgeReidentifyKey(releaseId: session.releaseId)
    }

    public var body: some View {
        Group {
            if session.isLoaded {
                MacReleaseEditor(
                    actionRow: .saving(saveRow),
                    commands: ReleaseEditorCommands(
                        identifyAutomatically: identifyAutomatically,
                        search: { openSearch(.search) },
                        metadataCommand: { command in
                            command.run(
                                resetToFileMetadata: session.applyFileTags,
                                clearMetadata: session.clearMetadata
                            )
                        },
                        unlink: session.unlink,
                        identifyEnabled: .live { !session.isBusy }
                    ),
                    card: card,
                    catalogs: catalogs,
                    tracks: ReleaseEditorTracks(
                        images: drawnImages,
                        sides: { session.tracks },
                        files: { session.files },
                        actions: tableActions
                    ),
                    editingCommands: session.editingCommands,
                    editable: .live { !session.isBusy },
                    searching: searchSection != nil,
                    search: {
                        if let searchSection {
                            ReleaseEditorCatalogSearch(
                                session: session,
                                section: searchSection,
                                searchKey: searchKey,
                                onOpenSection: { self.searchSection = $0 },
                                onBack: { self.searchSection = nil }
                            )
                        }
                    }
                )
            }
        }
        .onDisappear { endSearch() }
        .modifier(
            DropTracksConfirmation(
                session: session,
                presence: presence,
                uiStore: uiStore,
                onSaved: onSaved
            )
        )
        .tracksPresence(presence, inSheetOf: uiStore)
        .countsLayout(countsBody)
    }

    /// The images the editor draws, from the source the host chose, each
    /// with what a click on it does. The editor's sections call it in their
    /// own bodies.
    private var drawnImages: @MainActor () -> [ImportImage]? {
        { drawImages() }
    }

    private func drawImages() -> [ImportImage]? {
        switch images {
        case .folder(let images, let open):
            return images?.map { ImportImage($0, open: open) }
        case .release:
            let releaseId = session.releaseId
            return session.images?
                .map { image in
                    ImportImage(image, releaseId: releaseId) { key in
                        presentImageViewer(at: key)
                    }
                }
        }
    }

    /// The release's catalog records and Discogs' data notice, which the
    /// section that ends the card reads.
    private var catalogs: Reading<ReleaseEditorCatalogs> {
        let session = session
        return .live {
            ReleaseEditorCatalogs(
                records: session.records,
                discogsPage: session.discogsPage,
                link: nil
            )
        }
    }

    /// The card's parts, each read by the view that draws it.
    private var card: ReleaseEditorCard {
        let session = session
        return ReleaseEditorCard(
            values: { session.values },
            pressingOffers: { session.facts.pressingOffers },
            albumPeople: { session.albumArtists },
            writer: session.fieldWriter,
            cover: ReleaseCover(
                content: { session.cover.map { .libraryImage($0) } },
                onEdit: presentCoverPicker,
                drop: nil
            ),
            sourceAudio: { session.sourceAudio },
            album: { session.filedAlbum },
            albumActions: session.albumActions
        )
    }

    /// The table's actions on the session's form, including the place and
    /// audio file picks of each CUE sheet.
    private var tableActions: ReleaseTrackTableActions {
        ReleaseTrackTableActions(
            sheetCaption: SheetCaptionActions(
                open: openDocument,
                place: { sheetId, place in
                    session.pickSheetPlace(sheetId, place: place)
                },
                bind: { sheetId, fileReference, audioFileId in
                    session.pickSheetFile(
                        sheetId,
                        fileReference: fileReference,
                        audioFileId: audioFileId
                    )
                },
                choices: nil
            ),
            audition: TrackAuditionActions(
                preview: { _ in },
                stopPreview: {},
                playTrack: onPlayTrack
            ),
            editTrack: { await session.updateTrack($0, $1) },
            changeTasks: .uncounted
        )
    }

    /// Open Change cover over the editor; a pick writes the cover at once.
    private func presentCoverPicker() {
        presentImageViewer(at: nil)
    }

    /// Open the album's image viewer over the editor, on the lightbox at
    /// the image `focus` names, or on its grid with no focus; a pick writes
    /// the cover at once.
    private func presentImageViewer(at focus: BridgeCoverKey?) {
        let releaseEditor = releaseEditor
        let uiStore = uiStore
        let session = session
        let lightboxLoad = coverLightboxLoad
        uiStore.presentSheet(size: CoverGalleryFrame.sheetSize(in:)) { close in
            MacAlbumChangeCover(
                owner: .release(
                    id: session.releaseId,
                    open: releaseEditor.releaseGallery
                ),
                opensOn: focus,
                lightboxLoad: lightboxLoad,
                counting: session.unanswered,
                changeTasks: .uncounted,
                findRelease: MacFindRelease(
                    action: {
                        close()
                        openSearch(.search)
                    },
                    enabled: .live { !session.isBusy }
                ),
                refreshCovers: {
                    try await releaseEditor.refreshReleaseCovers(
                        session.releaseId
                    )
                },
                onSelect: { selection in
                    try await releaseEditor.changeCover(
                        session.releaseId,
                        selection
                    )
                },
                onDone: close
            )
        }
    }

    /// Open the release's document `fileId` in the viewer.
    private func openDocument(name: String, fileId: String) {
        let read = releaseEditor.readReleaseDocument
        let releaseId = session.releaseId
        uiStore.openDocument(name: name, counting: session.unanswered) {
            try await read(releaseId, fileId)
        }
    }

    /// Open the search and start identifying the release from its files.
    private func identifyAutomatically() {
        openSearch(.automatic)
        let importer = importer
        let uiStore = uiStore
        let releaseId = session.releaseId
        UnansweredCommand.task(counting: importer.unanswered) {
            do { try await importer.autoIdentifyRelease(releaseId) }
            catch { uiStore.showError(error) }
        }
    }

    /// Open the search on `section`, starting nothing.
    private func openSearch(_ section: FindOnlineSection) {
        if importStore.reIdentifyCandidates[searchKey] == nil {
            importStore.reIdentifyCandidates[searchKey] = Candidate(
                reIdentifyKey: searchKey,
                releaseId: session.releaseId,
                displayName: displayName
            )
        }
        searchSection = section
    }

    /// End the release's identification in core and forget its search, so
    /// the editor opened again starts fresh.
    private func endSearch() {
        guard importStore.reIdentifyCandidates[searchKey] != nil else {
            return
        }
        importStore.reIdentifyCandidates.removeValue(forKey: searchKey)
        let importer = importer
        let uiStore = uiStore
        let releaseId = session.releaseId
        UnansweredCommand.task(counting: importer.unanswered) {
            do { try await importer.endReleaseIdentification(releaseId) }
            catch { uiStore.showError(error) }
        }
    }
}

extension ReleaseEditorView {
    /// Cancel and Save, the step of an apply, and why the form can't be
    /// saved, each read where the row draws it.
    private var saveRow: ReleaseSaveRow {
        let session = session
        let onSaved = onSaved
        let (presence, uiStore) = (presence, uiStore)
        return ReleaseSaveRow(
            controls: {
                ReleaseEditControls(
                    changed: session.facts.changed,
                    isBusy: session.isBusy,
                    measuring: session.isSavingAudio
                        ? session.saveShare : nil,
                    reading: session.readingLine,
                    // Both actions capture values that stay equal while
                    // the form is shown. An action that captures the view
                    // compares unequal each time the row is drawn again, and
                    // its button then runs its body with nothing to change.
                    onCancel: { session.cancelChanges() },
                    onSave: {
                        session.save(
                            presence: presence,
                            uiStore: uiStore,
                            onSuccess: onSaved
                        )
                    }
                )
            },
            applying: { session.catalogApplying },
            notice: {
                session.validationMessage.map { DisplayError(line: $0) }
                    ?? session.failure
            }
        )
    }
}
