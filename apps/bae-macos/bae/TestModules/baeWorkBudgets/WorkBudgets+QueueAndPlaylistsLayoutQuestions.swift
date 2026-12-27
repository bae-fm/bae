extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the queue
    /// pane and of playlists.
    static let queueAndPlaylistsLayoutQuestionTotals: [Interaction: Int] = [
        .queueAndPlaylists(.dropAlbumsOnQueueButton): 0,
        // The cover and play button take their intrinsic sizes on both
        // paths into the queue. The text takes the remaining width.
        .queueAndPlaylists(.openQueuePane): 118,
        .queueAndPlaylists(.closeQueuePane): 0,
        // The window returns to the layout it had before the pane opened.
        .queueAndPlaylists(.closeSidePane): 0,
        .queueAndPlaylists(.selectPlaylistsTab): 120,
        // 8 of them go to the equatable wrapper of the page's header, and 6
        // to the page's container.
        .queueAndPlaylists(.openPlaylist): 312,
        .queueAndPlaylists(.backToPlaylists): 235,
        .queueAndPlaylists(.openNewPlaylist): 148,
        // The list lays out the new playlist's row, which arrives before the
        // create returns and the pane opens the playlist's page. 6 of them go
        // to the page's container.
        .queueAndPlaylists(.createPlaylist): 297,
        .queueAndPlaylists(.playPlaylist): 0,
        .queueAndPlaylists(.shufflePlaylist): 29,
        // One of them goes to the equatable wrapper of the page's header.
        .queueAndPlaylists(.savePlaylist): 4,
        .queueAndPlaylists(.deletePlaylist): 278,
        .queueAndPlaylists(.playPlaylistEntry): 0,
        // 40 of them go to the row menu that offers Remove from playlist.
        .queueAndPlaylists(.removePlaylistEntry): 70,
        .queueAndPlaylists(.toggleQueueFromViewMenu): 82,
        .queueAndPlaylists(.toggleQueueWithShortcut): 82,
        // The insert line and the dragged copy are in two overlays of the
        // list, which answer them as the line shows and goes.
        .queueAndPlaylists(.movePlaylistEntry): 24,
        .queueAndPlaylists(.dropTracksOnPlaylist): 0,
        // The insert line answers most of them as it shows, moves and goes,
        // and the added rows the rest.
        .queueAndPlaylists(.dropTracksIntoPlaylist): 57,
        .queueAndPlaylists(.selectQueueTab): 55,
        .queueAndPlaylists(.resumeFromQueueCard): 0,
        .queueAndPlaylists(.pauseFromQueueCard): 0,
        .queueAndPlaylists(.goToNowPlayingFromQueue): 0,
        .queueAndPlaylists(.openQueueCardMenu): 49,
        .queueAndPlaylists(.playQueuedEntry): 114,
        .queueAndPlaylists(.playQueuedEntryByDoubleClick): 55,
        .queueAndPlaylists(.removeQueuedEntry): 59,
        .queueAndPlaylists(.removeHoveredQueueEntry): 0,
        .queueAndPlaylists(.reorderQueuedEntry): 3,
        .queueAndPlaylists(.dropTracksOnEmptyQueue): 168,
        .queueAndPlaylists(.showUpcomingFailureDetails): 8,
        .queueAndPlaylists(.retryUpcoming): 72,
        .queueAndPlaylists(.clearUpNext): 2,
        .queueAndPlaylists(.clearPlayingFrom): 0,
        .queueAndPlaylists(.turnOnQueueShuffle): 0,
        .queueAndPlaylists(.turnOffQueueShuffle): 0,
        .queueAndPlaylists(.cancelPlaylistEdit): 0,
        // Repeats count from 404 to 456.
        .queueAndPlaylists(.cancelNewPlaylist): 456,
        // The sheet's fields lay out once as it opens.
        .queueAndPlaylists(.newPlaylistWithTrack): 466,
        .queueAndPlaylists(.showPlaylistReadFailure): 68,
        .queueAndPlaylists(.openListedTrackMenu): 39,
        .queueAndPlaylists(.saveListedTrackAs): 59,
        .queueAndPlaylists(.dropTracksOnQueueButton): 0,
        .queueAndPlaylists(.refuseDropOnQueueButton): 0,
    ]
}
