import AlbumTracks
import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import OSLog
import ReleaseEditing
import StorageManager
import SwiftUI

// MARK: - AlbumDetailView (wiring view)

public struct AlbumDetailView: View, Equatable {
    @CountsBody(AlbumDetailView.self)
    private var countsBody

    let albumId: String
    let library: Library
    @Environment(Playback.self)
    var playback
    @Environment(Queue.self)
    var queue
    @Environment(ReleaseEditor.self)
    var releaseEditor
    @Environment(Sync.self)
    var sync
    @Environment(Downloads.self)
    var downloads
    @Environment(Outputs.self)
    var outputs
    @Environment(ConfigStore.self)
    var configStore
    @Environment(TrackSave.self)
    var export
    @Environment(PlaybackStore.self)
    var playbackStore
    @Environment(UiStore.self)
    var uiStore
    // Absent in a window that hosts the detail without the library's reads.
    @Environment(LibraryProjectionStore.self)
    var libraryProjections: LibraryProjectionStore?
    @Environment(SettingsNavigation.self)
    var settingsNavigation
    @Environment(\.openSettingsWindow)
    var openSettings

    @State
    private var transferError: DisplayError?
    @State
    private var storageTask: Task<Void, Never>?
    /// The release the menu asked to delete, while its confirmation shows.
    @State
    private var releaseIdPendingDelete: String?
    /// The album the menu asked to delete, while its confirmation shows.
    @State
    private var albumIdPendingDelete: String?
    @State
    private var deleteError: DisplayError?
    @State
    private var exportError: DisplayError?
    @State
    private var exportTask: Task<Void, Never>?
    /// The view keeps one reader of the album page's four reads and asks it
    /// to show `albumId` and the release chosen on its page whenever either
    /// changes.
    @State
    private var pageReader: AlbumPageReader

    public init(albumId: String, library: Library) {
        self.albumId = albumId
        self.library = library
        _pageReader = State(initialValue: AlbumPageReader(library: library))
    }

    /// The detail of the same album in the same library: SwiftUI then keeps
    /// the view it has and runs no body. Without this, the reader that each
    /// new value makes for the state's start, which SwiftUI drops, makes
    /// every new value look new.
    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.albumId == rhs.albumId && lhs.library === rhs.library
    }

    /// What the reads last returned for the album shown, or why one failed.
    private var albumRead: LibraryProjectionState<AlbumDetail> {
        let state = pageReader.state
        return LibraryProjectionState(
            value: state.value.map(AlbumDetail.init(page:)),
            delivered: state.delivered,
            error: state.error
        )
    }

    public var body: some View {
        Group {
            if let detail = albumRead.value {
                let selectedDetail = detail.shownRelease
                let selectedReleaseId = selectedDetail.id
                MacAlbumPanel(
                    detail: detail,
                    onBrowseImages: {
                        presentImages(release: selectedDetail)
                    },
                    onSelectRelease: { releaseId in
                        selectRelease(releaseId, in: detail)
                    },
                    currentTrackId: playbackStore.nowPlaying.trackId,
                    currentReleaseId: playbackStore.nowPlaying.display?.library?
                        .releaseId,
                    isPlaying: playbackStore.nowPlaying.isPlaying,
                    onClose: { uiStore.closeAlbumDetail() },
                    onOpenArtist: { uiStore.navigate(to: $0) },
                    onPlay: {
                        playback.playRelease(selectedReleaseId, nil, false)
                    },
                    onShowDetails: {
                        presentDetails(detail)
                    },
                    onShuffle: {
                        playback.playRelease(selectedReleaseId, nil, true)
                    },
                    onPlayFromTrack: { trackId in
                        playback.playRelease(
                            selectedReleaseId,
                            trackId,
                            false
                        )
                    },
                    onTogglePlayPause: {
                        playback.playPause(for: playbackStore.nowPlaying)
                    },
                    onAddNext: { trackId in
                        queue.addNext([trackId])
                    },
                    onAddToQueue: { trackId in
                        queue.addToQueue([trackId])
                    },
                    onAddNextAlbum: {
                        queue.addNext(detail.tracks.map(\.id))
                    },
                    onAddAlbumToQueue: {
                        queue.addToQueue(detail.tracks.map(\.id))
                    },
                    onEdit: {
                        presentReleaseEditor(release: selectedDetail)
                    },
                    onOpenStorage: {
                        presentReleaseStorageSheet(
                            selectedDetail.id,
                            albumTitle: detail.album.title
                        )
                    },
                    onExportRelease: {
                        exportRelease(releaseId: selectedReleaseId)
                    },
                    onSaveReleaseAs: {
                        saveReleaseAs(releaseId: selectedReleaseId)
                    },
                    onSetPrimaryRelease: {
                        setPrimaryRelease(releaseId: selectedReleaseId)
                    },
                    onDeleteRelease: {
                        releaseIdPendingDelete = selectedReleaseId
                    },
                    onDeleteAlbum: {
                        albumIdPendingDelete = albumId
                    },
                    onExportTrack: { trackId in
                        exportTrack(trackId: trackId)
                    },
                    onRateAlbum: { stars in
                        rate(.album(id: albumId), stars)
                    },
                    onRateTrack: { trackId, stars in
                        rate(.track(id: trackId), stars)
                    },
                    onSetAlbumHearted: {
                        await setHearted(.album(id: albumId), $0)
                    },
                    onSetTrackHearted: { trackId, hearted in
                        await setHearted(.track(id: trackId), hearted)
                    },
                    playlists: trackPlaylistChoices,
                    picking: trackPicking,
                    drawsFrame: false
                )
                .stoppingAlignmentQuestions()
            }
            else {
                detailPlaceholder
            }
        }
        .albumExpansionReading(
            albumRead.value == nil && albumRead.error == nil
        )
        .albumExpansionShowing(albumRead.value?.album.id)
        .readOnAppear { showAlbum() }
        .readOnChange(of: albumRequest) { showAlbum() }
        // The picks are tracks of the release the page shows, so the page
        // clears them when it shows another release or closes.
        .onChange(of: albumRead.value?.shownRelease.id) {
            uiStore.pickedTracks.clear()
        }
        .onDisappear {
            uiStore.pickedTracks.clear()
            pageReader.close()
            uiStore.dismissAllModals()
            uiStore.dismissAllSheets()
            exportTask?.cancel()
            storageTask?.cancel()
        }
        .errorAlert("Transfer failed", error: $transferError)
        .errorAlert("Export failed", error: $exportError)
        .errorAlert("Delete failed", error: $deleteError)
        .macAlert(item: $releaseIdPendingDelete) { releaseId in
            DeleteReleaseConfirmation.alert {
                let releaseEditor = releaseEditor
                // Close the detail only once the delete succeeds: a failure keeps
                // the release in view and surfaces the error, rather than closing
                // over a release that is still there.
                Task {
                    do {
                        try await releaseEditor.deleteRelease(releaseId)
                        uiStore.closeAlbumDetail()
                    }
                    catch {
                        deleteError = DisplayError(error)
                    }
                }
            }
        }
        .deleteAlbumConfirmation(albumId: $albumIdPendingDelete) { albumId in
            let library = library
            // A failure keeps the album in view with the error; once the
            // delete succeeds, the grid closes the detail as the album
            // leaves its list.
            Task {
                do {
                    try await library.albumWrites.deleteAlbum(albumId)
                }
                catch {
                    deleteError = DisplayError(error)
                }
            }
        }
        .countsLayout(countsBody)
    }

    // MARK: - Data helpers

    /// What the view reads: the album, and the release chosen on its page.
    private var albumRequest: BridgeAlbumDetailRequest {
        BridgeAlbumDetailRequest(
            albumId: albumId,
            chosenReleaseId: uiStore.selectedReleaseIdByAlbum[albumId],
            trackId: nil
        )
    }

    /// Point the view's reads at `albumRequest`. When the request names
    /// another album or another release of the same album, the view keeps
    /// drawing the last value until the new one arrives, so that the page
    /// changes what it shows in place. A read of another album that fails
    /// shows its failure in place of the last album.
    private func showAlbum() {
        pageReader.show(albumRequest)
    }

    /// What shows before the album page's reads deliver their first
    /// value: nothing, since a local read lands at once, or why it failed,
    /// with Retry.
    @ViewBuilder
    private var detailPlaceholder: some View {
        if let error = albumRead.error {
            MacNotice(
                error: error,
                look: .centered,
                action: error.retryAction {
                    pageReader.retry()
                }
            )
        }
        else {
            Color.clear
        }
    }

    /// Show the release `releaseId`, which the person picked. Picking the
    /// primary release clears the choice instead of storing it.
    private func selectRelease(_ releaseId: String, in detail: AlbumDetail) {
        if releaseId == detail.album.primaryReleaseId {
            uiStore.clearSelectedRelease(inAlbum: albumId)
        }
        else {
            uiStore.selectRelease(releaseId, inAlbum: albumId)
        }
    }
}

// MARK: - Modal presenters

extension AlbumDetailView {
    /// The release's pictures in the lightbox, on its cover's own entry.
    private func presentImages(release: ReleaseDetail) {
        let releaseId = release.id
        let releaseEditor = releaseEditor
        let uiStore = uiStore
        let gallery = CoverGalleryState(
            owner: .release(id: releaseId, open: releaseEditor.releaseGallery),
            onFailure: { uiStore.showError($0) },
            refresh: { try await releaseEditor.refreshReleaseCovers(releaseId) }
        )
        uiStore.presentLightbox(.release(gallery))
        gallery.start()
    }

    /// Open the one release editor on `release`, as the library holds it.
    private func presentReleaseEditor(release: ReleaseDetail) {
        let releaseId = release.id
        let displayName = release.displayName
        let currentAlbumId = albumId
        let releaseEditor = releaseEditor
        Task {
            do {
                let opened = try await releaseEditor.openReleaseEdit(releaseId)
                uiStore.presentSheet(
                    size: ReleaseEditorSheet.sheetSize(in:)
                ) { _ in
                    ReleaseEditorSheet(
                        releaseId: releaseId,
                        displayName: displayName,
                        opened: opened,
                        commands: releaseEditor.editCommands(),
                        onSaved: { albumId in
                            uiStore.dismissAllSheets()
                            // A release the save moved is shown where it went.
                            if albumId != currentAlbumId {
                                uiStore.navigateToAlbum(
                                    albumId,
                                    releaseId: releaseId
                                )
                            }
                        },
                        onClose: { uiStore.dismissAllSheets() }
                    )
                }
            }
            catch {
                uiStore.showError(error)
            }
        }
    }

    /// The shown release's Details, in a sheet that follows its own read.
    private func presentDetails(_ detail: AlbumDetail) {
        let releaseId = detail.shownRelease.id
        uiStore.presentSheet { close in
            MacReleaseDetailsContainer(
                releaseId: releaseId,
                onDone: close
            )
            .frame(width: 1100, height: 820)
            .background(Theme.surfaceElevated)
        }
    }

    private func presentReleaseStorageSheet(
        _ releaseId: String,
        albumTitle: String
    ) {
        uiStore.presentSheet { close in
            AskingStorageSheet { asksBeforeUnpinning in
                ReleaseStorageSheet(
                    releaseId: releaseId,
                    albumTitle: albumTitle,
                    asksBeforeUnpinning: asksBeforeUnpinning,
                    onAction: { action in
                        performStorageAction(action, releaseId: releaseId)
                    },
                    onUnpinConfirmed: { dontShowAgain in
                        unpinRelease(
                            releaseId: releaseId,
                            steps: UnpinAsk.steps(
                                after: .unpin(dontShowAgain: dontShowAgain)
                            )
                        )
                    },
                    onCancelPin: { cancelPin(releaseId: releaseId) },
                    onExport: { exportRelease(releaseId: releaseId) },
                    onSaveAs: { saveReleaseAs(releaseId: releaseId) },
                    onDone: close,
                )
            }
            .frame(width: 640, height: 600)
            .background(Theme.surfaceElevated)
        }
    }

    private func performStorageAction(
        _ action: BridgeReleaseStorageAction,
        releaseId: String
    ) {
        switch action {
        case .pin:
            pinRelease(releaseId: releaseId)
        case .unpin:
            unpinRelease(releaseId: releaseId, steps: UnpinAsk.withoutAsking)
        case .upload:
            presentMoveToCloudConfirmSheet(releaseId: releaseId)
        case .moveToThisDevice:
            makeReleaseLocal(releaseId: releaseId)
        }
    }

    /// Export a release verbatim to a folder — a pure copy-out that reproduces
    /// the imported file set. Changes no state, so it's offered regardless of the
    /// release's locality. The copy runs on the output queue and surfaces in the
    /// Storage Manager's inspector for the release.
    private func exportRelease(releaseId: String) {
        guard let targetDir = OutputTarget.resolveExportDir() else {
            return
        }
        Task {
            do {
                try await outputs.enqueueExport(releaseId, targetDir)
            }
            catch {
                exportError = DisplayError(error)
            }
        }
    }

    /// Save a release under a chosen preset + folder — a rendered workup (decode,
    /// encode, tags, cover) rather than a verbatim copy. Runs on the same output
    /// queue as export.
    private func saveReleaseAs(releaseId: String) {
        Task {
            guard
                let target = await OutputTarget.resolveReleaseSave(
                    configStore: configStore,
                    outputs: outputs,
                    openFormats: openSaveAsSettings
                )
            else {
                return
            }
            do {
                try await outputs.enqueueReleaseSave(
                    releaseId,
                    target.targetDir,
                    target.presetId
                )
            }
            catch {
                exportError = DisplayError(error)
            }
        }
    }

    /// Settings at the Save as pane, in front of whichever save panel asked.
    private func openSaveAsSettings() {
        settingsNavigation.open(.formats, present: { openSettings() })
    }

    private func presentMoveToCloudConfirmSheet(releaseId: String) {
        uiStore.presentSheet { close in
            MoveToCloudConfirmSheet(
                onConfirm: {
                    close()
                    moveReleaseToCloud(releaseId: releaseId)
                },
                onCancel: close,
            )
            .frame(width: 420)
        }
    }

    // MARK: - Actions

    /// Run one storage transition with the shared cancel-prior/error plumbing.
    /// `transition` is the single bridge call that
    /// differs per action. The bridge call is async (it descends into the cloud
    /// future chain on a runtime worker); progress is rendered from the
    /// subscribed release summary, not from local view state.
    private func runStorageTransition(
        _ transition: @escaping @Sendable () async throws -> Void
    ) {
        transferError = nil
        storageTask?.cancel()
        storageTask = Task {
            do {
                try await transition()
            }
            catch is CancellationError {}
            catch {
                transferError = DisplayError(error)
            }
        }
    }

    private func pinRelease(releaseId: String) {
        // Pinning enqueues on the download queue rather than awaiting
        // a per-release transition. The sheet's download status tracks the
        // entry from subscribed release values; the storage state flips when
        // the live album detail delivers the worker's database commit.
        // Queueing itself can fail, and shows why where the other transitions do.
        let downloads = downloads
        runStorageTransition {
            try await downloads.queuePins([releaseId])
        }
    }

    /// End a pin that waits in the download queue.
    private func cancelPin(releaseId: String) {
        let downloads = downloads
        runStorageTransition {
            try await downloads.cancelDownload(releaseId)
        }
    }

    private func unpinRelease(releaseId: String, steps: [UnpinAsk.Step]) {
        let downloads = downloads
        runStorageTransition {
            try await UnpinAsk.run(
                steps,
                stopAsking: {
                    try await downloads.setAskBeforeUnpinning(false)
                },
                unpin: { try await downloads.unpinReleases([releaseId]) }
            )
        }
    }

    private func moveReleaseToCloud(releaseId: String) {
        let releaseEditor = releaseEditor
        runStorageTransition {
            try await releaseEditor.moveReleaseToCloud(releaseId)
        }
    }

    private func makeReleaseLocal(releaseId: String) {
        guard
            let newPath =
                StorageActionRunner.promptMoveToThisDeviceDestination()
        else {
            return
        }
        let releaseEditor = releaseEditor
        runStorageTransition {
            try await releaseEditor.moveReleasesToThisDevice(
                [releaseId],
                newPath
            )
        }
    }

    private func setPrimaryRelease(releaseId: String) {
        let library = library
        let albumId = albumId
        Task {
            do {
                try await library.albumWrites.setPrimaryRelease(
                    albumId,
                    releaseId
                )
            }
            catch {
                // No line means a cancellation, which raises no alert. The
                // typed failure carries through so the alert can still show the
                // fault and offer Copy details.
                guard let displayed = DisplayError(error) else { return }
                uiStore.showError(
                    displayed.addingContext(
                        String(localized: "Failed to set primary release")
                    )
                )
            }
        }
    }

    private func exportTrack(trackId: String) {
        let saveAs = TrackSaveAs(
            export: export,
            configStore: configStore,
            outputs: outputs,
            openFormats: openSaveAsSettings
        )
        exportTask?.cancel()
        exportTask = Task {
            do {
                try await saveAs.run(trackId: trackId)
            }
            catch is CancellationError {
                // view dismissed mid-save; OutputFileGuard cleaned up
            }
            catch {
                exportError = DisplayError(error)
            }
        }
    }
}

/// The Storage sheet that `sheet` makes, with Unpin asking first as the
/// person's "Ask before unpinning" says now.
private struct AskingStorageSheet: View {
    @CountsBody(AskingStorageSheet.self)
    private var countsBody

    @Environment(ConfigStore.self)
    private var configStore
    let sheet: (_ asksBeforeUnpinning: Bool) -> ReleaseStorageSheet

    var body: some View {
        sheet(configStore.config.askBeforeUnpinning)
            .countsLayout(countsBody)
    }
}
