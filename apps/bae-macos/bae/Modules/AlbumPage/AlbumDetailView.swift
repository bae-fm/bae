import AlbumTracks
import AppKit
import BaeKit
import BaeKitConcurrency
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
    @Environment(\.filePanels)
    private var filePanels
    @Environment(\.libraryHome)
    private var home
    @Environment(Playback.self)
    var playback
    @Environment(Queue.self)
    var queue
    @Environment(ReleaseEditor.self)
    var releaseEditor
    @Environment(Downloads.self)
    var downloads
    @Environment(Sync.self)
    private var sync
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
    @Environment(\.commandCount)
    var commandCount
    @Environment(BugReports.self)
    private var bugReports

    /// The release the menu asked to delete, while its confirmation shows.
    @State
    private var releaseIdPendingDelete: String?
    /// The album the menu asked to delete, while its confirmation shows.
    @State
    private var albumIdPendingDelete: String?
    /// Edit's read of the release, which another Edit and closing the page
    /// cancel.
    @State
    private var editTask = CancellableTaskSlot()
    /// The live reads the grid opened when the person chose this album.
    private let pageReader: AlbumPageReader

    /// Draw the help tag of Not on this device, which a shot cannot get from
    /// the system.
    private let showsUnplayableHelp: Bool

    public init(
        albumId: String,
        library: Library,
        pageReader: AlbumPageReader,
        showsUnplayableHelp: Bool = false
    ) {
        self.albumId = albumId
        self.library = library
        self.pageReader = pageReader
        self.showsUnplayableHelp = showsUnplayableHelp
    }

    public nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.pageReader === rhs.pageReader
    }

    /// What the reads last returned for the album shown, or why one failed.
    private var albumRead: LibraryProjectionState<AlbumDetail> {
        pageReader.state.map {
            AlbumDetail(page: $0, reportingTo: bugReports)
        }
    }

    public var body: some View {
        Group {
            // A read that failed after the page showed keeps its last value
            // beside the error, and the error takes the page's place.
            if let error = pageReader.state.error {
                MacNotice(
                    error: error,
                    look: .centered,
                    action: error.retryAction {
                        pageReader.retry()
                    }
                )
            }
            else if let detail = albumRead.value {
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
                        presentReleaseEditor(
                            release: selectedDetail,
                            albumTitle: detail.album.title
                        )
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
                    showsUnplayableHelp: showsUnplayableHelp,
                    drawsFrame: false
                )
                .stoppingAlignmentQuestions()
            }
            else {
                Color.clear
            }
        }
        // The picks are tracks of the release the page shows, so the page
        // clears them when it shows another release or closes.
        .onChange(of: albumRead.value?.shownRelease.id) {
            uiStore.pickedTracks.clear()
        }
        .onDisappear {
            uiStore.pickedTracks.clear()
            uiStore.dismissAllSheets()
            editTask.cancel()
        }
        .macAlert(item: $releaseIdPendingDelete) { releaseId in
            DeleteReleaseConfirmation.alert(home: home) {
                let deleteRelease = releaseEditor.deleteRelease
                delete { try await deleteRelease(releaseId) }
            }
        }
        .deleteAlbumConfirmation(albumId: $albumIdPendingDelete) { albumId in
            let deleteAlbum = library.albumWrites.deleteAlbum
            delete {
                try await deleteAlbum(albumId)
                return true
            }
        }
        .countsLayout(countsBody)
    }

    // MARK: - Data helpers

    /// Delete the album or its shown release through `write`, which answers
    /// whether the album went with it. The detail closes once the delete
    /// succeeds, unless the person opened another album by then. A failed
    /// delete keeps it open and says why.
    private func delete(
        _ write: @escaping @Sendable () async throws -> Bool
    ) {
        let pageReader = pageReader
        let albumId = albumId
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await pageReader.delete(write) {
                    uiStore.closeAlbumDetail(ifSelected: albumId)
                }
            }
            catch {
                uiStore.showDeleteFailure(error)
            }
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
            refresh: {
                try await releaseEditor.refreshReleaseCovers(releaseId)
            },
            counting: commandCount
        )
        uiStore.presentLightbox(.release(gallery))
        gallery.start()
    }

    /// Open the one release editor on `release`, as the library holds it.
    private func presentReleaseEditor(
        release: ReleaseDetail,
        albumTitle: String
    ) {
        let releaseId = release.id
        let currentAlbumId = albumId
        let releaseEditor = releaseEditor
        editTask.replace(counting: commandCount) {
            do {
                let opened = try await releaseEditor.openReleaseEdit(releaseId)
                try Task.checkCancellation()
                let session = ReleaseMetadataEditSession(
                    releaseId: releaseId,
                    opened: opened,
                    commands: releaseEditor.editCommands()
                )
                uiStore.presentSheet(size: MacAlbumEdit.sheetSize(in:)) { _ in
                    MacAlbumEdit(
                        session: session,
                        albumTitle: albumTitle,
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
                guard !Task.isCancelled else { return }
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
                MacAlbumStorage(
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
                    onRetryPin: { retryPin(releaseId: releaseId) },
                    onCancelUpload: { cancelUpload(releaseId: releaseId) },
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
            moveReleaseToCloud(releaseId: releaseId)
        case .moveToThisDevice:
            makeReleaseLocal(releaseId: releaseId)
        }
    }

    /// Export a release verbatim to a folder — a pure copy-out that reproduces
    /// the imported file set. Changes no state, so it's offered regardless of the
    /// release's locality. The copy runs on the output queue and surfaces in the
    /// Storage Manager's inspector for the release.
    private func exportRelease(releaseId: String) {
        guard
            let targetDir = uiStore.chosen(
                failureTitle: String(localized: "Export failed"),
                {
                    try OutputTarget.resolveExportDir(
                        panels: filePanels,
                        reportingTo: bugReports
                    )
                }
            )
        else {
            return
        }
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await outputs.enqueueExport(releaseId, targetDir)
            }
            catch {
                uiStore.showError(
                    error,
                    title: String(localized: "Export failed")
                )
            }
        }
    }

    /// Save a release under a chosen preset + folder — a rendered workup (decode,
    /// encode, tags, cover) rather than a verbatim copy. Runs on the same output
    /// queue as export.
    private func saveReleaseAs(releaseId: String) {
        let uiStore = uiStore
        Task {
            guard
                let target = await uiStore.chosen(
                    failureTitle: String(localized: "Export failed"),
                    {
                        try await OutputTarget.resolveReleaseSave(
                            panels: filePanels,
                            configStore: configStore,
                            outputs: outputs,
                            formats: SaveFormatPicker.Host(
                                openFormats: openSaveAsSettings,
                                showError: { uiStore.showError($0) }
                            ),
                            reportingTo: bugReports
                        )
                    }
                )
            else {
                return
            }
            // The save counts from the person's answer in the panel.
            await UnansweredCommand.run(counting: commandCount) {
                do {
                    try await outputs.enqueueReleaseSave(
                        releaseId,
                        target.targetDir,
                        target.presetId
                    )
                }
                catch {
                    uiStore.showError(
                        error,
                        title: String(localized: "Export failed")
                    )
                }
            }
        }
    }

    /// Settings at the Save as pane, in front of whichever save panel asked.
    private func openSaveAsSettings() {
        settingsNavigation.open(.saveAs, present: { openSettings() })
    }

    // MARK: - Actions

    /// Run one storage transition and show its failure on the app's alert.
    /// Nothing cancels it: the person asked for it, so closing the page or
    /// choosing another action leaves it running. `transition` is the single
    /// bridge call that differs per action. The bridge call is async (it
    /// descends into the cloud future chain on a runtime worker); progress is
    /// rendered from the subscribed release summary, not from local view
    /// state.
    private func runStorageTransition(
        _ transition: @escaping @Sendable () async throws -> Void
    ) {
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await transition()
            }
            catch is CancellationError {}
            catch let error as StorageActionDidNothing {
                // No transfer ran, so none failed.
                uiStore.showError(error)
            }
            catch {
                uiStore.showError(
                    error,
                    title: String(localized: "Transfer failed")
                )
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

    /// Ask again for a pin that waits for an original.
    private func retryPin(releaseId: String) {
        let downloads = downloads
        runStorageTransition {
            try await downloads.retryDownload(releaseId)
        }
    }

    /// End a failed move to the cloud.
    private func cancelUpload(releaseId: String) {
        let sync = sync
        runStorageTransition {
            try await sync.cancelReleaseTransition(releaseId)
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
            let newPath = uiStore.chosen(
                failureTitle: String(localized: "Transfer failed"),
                {
                    try StorageActionRunner.promptMoveToThisDeviceDestination(
                        panels: filePanels,
                        reportingTo: bugReports
                    )
                }
            )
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
        UnansweredCommand.task(counting: commandCount) {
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
            panels: filePanels,
            bugReporter: bugReports,
            export: export,
            configStore: configStore,
            outputs: outputs,
            formats: SaveFormatPicker.Host(
                openFormats: openSaveAsSettings,
                showError: { [uiStore] in uiStore.showError($0) }
            )
        )
        let uiStore = uiStore
        saveAs.start(
            trackId: trackId,
            counting: commandCount
        ) { error in
            uiStore.showError(
                error,
                title: String(localized: "Export failed")
            )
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
    let sheet: (_ asksBeforeUnpinning: Bool) -> MacAlbumStorage

    var body: some View {
        sheet(configStore.config.askBeforeUnpinning)
            .countsLayout(countsBody)
    }
}
