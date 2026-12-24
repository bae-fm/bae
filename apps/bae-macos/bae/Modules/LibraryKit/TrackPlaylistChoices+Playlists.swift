import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices

extension TrackPlaylistChoices {
    /// The playlists a track's menu can add to, from the library's reads, and what
    /// choosing one does: it adds the tracks picked in `list` to the end of
    /// the playlist, or starts a playlist with them. When a write fails,
    /// `uiStore` shows the error.
    @MainActor
    public static func of(
        projections: LibraryProjectionStore?,
        list: BridgeTrackList,
        library: Library,
        uiStore: UiStore
    ) -> TrackPlaylistChoices {
        TrackPlaylistChoices(
            offer: projections.map {
                Offer(
                    targets: $0.playlistAddTargets,
                    targetsEmpty: $0.playlistAddTargetsEmpty,
                    canCreate: $0.canCreatePlaylist
                )
            } ?? .notOffered,
            onAdd: { trackIds, playlistId in
                addToPlaylist(
                    trackIds: trackIds,
                    from: list,
                    playlistId: playlistId,
                    library: library,
                    uiStore: uiStore
                )
            },
            onNewPlaylist: { trackIds in
                uiStore.presentNewPlaylist(
                    NewPlaylistSheetState(
                        picked: DraggedTracks(list: list, trackIds: trackIds)
                    )
                )
            },
            onShowDetails: { error in
                uiStore.showError(
                    error,
                    title: String(localized: "Could not read your library")
                )
            }
        )
    }

    /// Add the `trackIds` picked in `list` to the end of the playlist
    /// `playlistId`, in the order the list shows them; if the write fails,
    /// `uiStore` shows the error and no tracks are added.
    private static func addToPlaylist(
        trackIds: [String],
        from list: BridgeTrackList,
        playlistId: String,
        library: Library,
        uiStore: UiStore
    ) {
        // The write is the person's change to the playlist, so it finishes
        // even after the list closes; nothing holds the task.
        UnansweredCommand.task(counting: library.unanswered) {
            do {
                try await library.playlistWrites.appendPicked(
                    playlistId,
                    list,
                    trackIds
                )
            }
            catch {
                await uiStore.showError(error)
            }
        }
    }
}

extension TrackPlaylistChoices.Offer {
    /// What the reads of the person's playlists, of whether they have none and
    /// of whether they can make one give. A read that fails after it answered
    /// keeps its last answer.
    init(
        targets: LibraryProjectionState<[BridgePlaylistCard]>,
        targetsEmpty: LibraryProjectionState<Bool>,
        canCreate: LibraryProjectionState<Bool>
    ) {
        func failure<Value>(_ read: LibraryProjectionState<Value>)
            -> DisplayError?
        {
            read.delivered ? nil : read.error
        }
        if canCreate.value == false {
            self = .notOffered
        }
        else if canCreate.value == true, let playlists = targets.value,
            let none = targetsEmpty.value
        {
            self = .offered(playlists, targetsEmpty: none)
        }
        else if let error = failure(targets) ?? failure(targetsEmpty)
            ?? failure(canCreate)
        {
            self = .unread(error)
        }
        else {
            self = .notOffered
        }
    }
}
