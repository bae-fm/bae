import BaeKit
import BaeKitServices
import BaeKitViews
import Combine
import DocumentViewer
import ImportPreview
import ImportWindow
import LibraryKit
import LibraryScreen
import MacComponents
import MacServices
import NowPlaying
import PlaybackPanes
import SwiftUI
import UniformTypeIdentifiers

/// The space the search dropdown is placed in: the whole window's content,
/// where the title bar reports the search field's frame.
enum SearchOverlaySpace {
    static let name = "searchOverlay"
}

/// Reads the stores for `MacMainWindow` and holds what surrounds it: the
/// layers over it, the search dropdown, the file importer and the alerts.
struct MacMainWindowContainer: View {
    @CountsBody(MacMainWindowContainer.self)
    private var countsBody

    @Environment(Queue.self)
    var queue
    @Environment(Library.self)
    var library
    @Environment(Importer.self)
    var importer
    @Environment(ImportStore.self)
    var importStore
    @Environment(PreviewAudio.self)
    var previewAudio
    @Environment(UiStore.self)
    var uiStore
    @Environment(PlaybackStore.self)
    var playbackStore
    @Environment(Playback.self)
    var playback
    @Environment(LibraryBrowseSession.self)
    var session
    @Environment(CastStart.self)
    var castStart
    @State
    private var searchText: String
    private let initialHoveredQueueEntry: String?
    /// The lightbox's image as it loads.
    @State
    private var lightboxLoad: LightboxImageLoad
    /// The dropdown card's height, which with its place sets the region the
    /// dismiss monitor leaves alone, so interactions inside the card don't
    /// close it.
    @State
    private var searchCardHeight: CGFloat = 0
    /// Where the search field is, measured from the window's trailing edge,
    /// as the title bar reports it. It holds no width of the window, so a
    /// resize does not change it and does not rerun this view.
    @State
    private var searchFieldPlace: SearchFieldPlace?

    /// The window with `searchText` typed in the search field, whose lightbox
    /// loads its image in `lightboxLoad`.
    init(
        searchText: String = "",
        initialHoveredQueueEntry: String? = nil,
        lightboxLoad: LightboxImageLoad = LightboxImageLoad()
    ) {
        _searchText = State(initialValue: searchText)
        _lightboxLoad = State(initialValue: lightboxLoad)
        self.initialHoveredQueueEntry = initialHoveredQueueEntry
    }

    private var queueActions: QueueActions {
        QueueActions(library: library, queue: queue, uiStore: uiStore)
    }

    /// What the window shows over its content, each over the one before: the
    /// lightbox, the audio preview, each modal, and the document
    /// viewer, over the modal it may have been opened from.
    private var layers: [MacLayer] {
        var layers: [MacLayer] = []
        if let lightbox = uiStore.lightbox {
            layers.append(
                MacLayer(id: "lightbox", fades: true) {
                    LightboxLayer(
                        lightbox: lightbox,
                        load: lightboxLoad,
                        onDismiss: { uiStore.closeLightbox() }
                    )
                }
            )
        }
        if let preview = importStore.previewState.active {
            layers.append(
                MacLayer(id: "preview") {
                    PreviewOverlay(
                        name: preview.target.name,
                        isPlaying: preview.isPlaying
                    )
                }
            )
        }
        for (index, modal) in uiStore.modalStack.enumerated() {
            layers.append(
                MacLayer(id: "modal \(index)") {
                    MacModal(
                        onDismiss: { uiStore.dismissModal() },
                        size: modal.size,
                        content: modal.content
                    )
                }
            )
        }
        if let document = uiStore.document {
            layers.append(
                MacLayer(id: "document") {
                    MacModal(onDismiss: { uiStore.dismissDocument() }) {
                        DocumentViewerView(
                            name: document.name,
                            text: document.text,
                            onClose: { uiStore.dismissDocument() }
                        )
                    }
                }
            )
        }
        return layers
    }

    var body: some View {
        // The window's layout reads the store, which an environment value
        // read outside the body would not give it.
        let uiStore = uiStore
        MacMainWindow(showSidePane: { uiStore.showSidePane }) {
            // The title bar stands in a view of its own at the window's top
            // left, so its space has the window's origin.
            MacTitleBar(
                searchText: $searchText,
                onSearchFieldPlace: { searchFieldPlace = $0 }
            )
            .coordinateSpace(name: SearchOverlaySpace.name)
        } content: {
            // Only the active section is mounted: `.onHover` tracking
            // areas ignore opacity, so a hidden one would leak hover.
            if uiStore.activeSection == .library {
                LibraryView()
            }
            else {
                MacImportWindow(endEditing: endEditing)
            }
        } queuePanel: {
            MacQueuePanelContainer(
                initialHoveredEntry: initialHoveredQueueEntry,
                onClose: {
                    uiStore.setSidePanePresented(false)
                },
                onInsertTracks: { dropped, index in
                    queueActions.insertDropped(
                        dropped,
                        at: index,
                        order: AlbumGridOrder(session: session)
                    )
                }
            )
        } nowPlayingBar: {
            MacNowPlayingBarContainer(
                onDropToQueue: { dropped in
                    queueActions.addDropped(
                        dropped,
                        order: AlbumGridOrder(session: session)
                    )
                },
            )
        }
        .macLayers(layers)
        .overlay {
            if uiStore.showSearchPopover, uiStore.searchResults != nil,
                let place = searchFieldPlace
            {
                // Hangs under the title bar, 4 points below it, with its
                // trailing edge on the field's; the monitor below dismisses it
                // and lets the click through.
                MacSearchCard(
                    results: uiStore.searchResults,
                    onSelectAlbum: selectAlbum,
                    onSelectTrack: selectTrack,
                    onSelectArtist: selectArtist,
                    onSelectComposer: selectComposer,
                    onSelectWork: selectWork,
                )
                .onGeometryChange(for: CGFloat.self) {
                    $0.size.height
                } action: {
                    searchCardHeight = $0
                }
                .padding(.trailing, place.field.trailingInset)
                .padding(.top, place.cardTop)
                .frame(
                    maxWidth: .infinity,
                    maxHeight: .infinity,
                    alignment: .topTrailing
                )
                .background(
                    SearchDismissMonitor(
                        insideRegions: [
                            TrailingRegion(
                                trailingInset: place.field.trailingInset,
                                top: place.cardTop,
                                width: MacSearchCard.width,
                                height: searchCardHeight
                            ),
                            place.field,
                        ],
                        onClickAway: {
                            uiStore.showSearchPopover = false
                            NSApp.keyWindow?.makeFirstResponder(nil)
                        },
                        onScrollAway: {
                            uiStore.showSearchPopover = false
                        }
                    )
                )
            }
        }
        .coordinateSpace(name: SearchOverlaySpace.name)
        // Clicking anywhere that is not a text field ends the active field
        // edit, in this window and in popovers alike.
        .background(FieldClickAwayMonitor())
        .opensWithoutFieldFocus()
        .playbackFailureAlert(
            playbackStore,
            pairAgain: { castStart.cast(to: $0) }
        ) {
            let playback = playback
            Task {
                do { try await playback.dismissFailure() }
                catch { uiStore.showError(error) }
            }
        }
        .sheet(
            item: Binding(
                get: { castStart.codeSheet },
                set: { if $0 == nil { castStart.cancelCode() } }
            )
        ) { sheet in
            CastCodeSheet(
                sheet: sheet,
                onPair: { castStart.pair(code: $0) },
                onCancel: { castStart.cancelCode() }
            )
        }
        .sheet(
            item: Binding(
                get: { uiStore.sheet },
                set: { if $0 == nil { uiStore.dismissSheet() } }
            )
        ) { sheet in
            sheet.content()
        }
        .castRefusalAlert(castStart)
        .newPlaylistSheet()
        .fileImporter(
            isPresented: Binding(
                get: { uiStore.isImportFolderPickerPresented },
                set: { uiStore.setImportFolderPickerPresented($0) }
            ),
            allowedContentTypes: [.directory],
            onCompletion: { importFolderEntry.take($0) }
        )
        .fileDialogDefaultDirectory(.homeDirectory)
        .fileDialogMessage("Select a folder to watch for music to import")
        .fileDialogConfirmationLabel("Add")
        .toolbar(.hidden)
        .ignoresSafeArea(.all, edges: .top)
        .onDrop(of: [.fileURL], isTargeted: nil) {
            importFolderEntry.take(dropped: $0)
        }
        .sidePausePromptAlert(showError: { uiStore.showError($0) })
        // An import-audio shot ends with the library session, not a tab.
        .onDisappear { previewAudio.previewStop() }
        .countsLayout(countsBody)
    }

    private func endEditing() {
        NSApp.keyWindow?.makeFirstResponder(nil)
    }

    // MARK: - Import entry

    private var importFolderEntry: ImportFolderEntry {
        ImportFolderEntry(importer: importer, uiStore: uiStore)
    }
}

/// The window's lightbox once core's read says where it stands. It reads that
/// itself, so a step through the images redraws only the lightbox's layer.
private struct LightboxLayer: View {
    @CountsBody(LightboxLayer.self)
    private var countsBody

    let lightbox: PresentedLightbox
    let load: LightboxImageLoad
    let onDismiss: () -> Void

    var body: some View {
        Group {
            switch lightbox {
            case .folder(let lightbox):
                if let place = lightbox.place {
                    MacLightbox(
                        place: place,
                        load: load,
                        onSelect: { lightbox.focus($0) },
                        onDismiss: onDismiss
                    )
                }
            case .release(let gallery):
                if let place = gallery.content.place {
                    MacLightbox(
                        place: place,
                        load: load,
                        onSelect: { gallery.focus($0) },
                        onDismiss: onDismiss
                    )
                }
            }
        }
        .countsLayout(countsBody)
    }
}

// MARK: - Search selection

extension MacMainWindowContainer {
    private func selectAlbum(_ albumId: String) {
        closeSearchPopover()
        uiStore.navigateToAlbum(albumId)
    }

    private func selectTrack(_ track: BridgeListedTrack) {
        closeSearchPopover()
        uiStore.navigateToAlbum(
            track.display.albumId,
            trackId: track.trackId,
            releaseId: track.display.releaseId
        )
    }

    private func selectArtist(_ personId: String) {
        closeSearchPopover()
        uiStore.openPerson(personId)
    }

    private func selectComposer(_ personId: String) {
        closeSearchPopover()
        uiStore.openPerson(personId)
    }

    private func selectWork(_ workId: String) {
        closeSearchPopover()
        uiStore.openWork(workId)
    }

    private func closeSearchPopover() {
        uiStore.showSearchPopover = false
        searchText = ""
        NSApp.keyWindow?.makeFirstResponder(nil)
        uiStore.searchResults = nil
    }
}
