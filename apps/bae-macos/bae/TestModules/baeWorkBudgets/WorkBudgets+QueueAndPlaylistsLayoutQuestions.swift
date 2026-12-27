extension WorkBudgets {
    /// The totals of `layoutQuestionTotals` for the interactions of the queue
    /// pane and of playlists.
    static let queueAndPlaylistsLayoutQuestionTotals: [Interaction: Int] = [
        .dropAlbumsOnQueueButton: 0,
        // The cover and play button take their intrinsic sizes on both
        // paths into the queue. The text takes the remaining width.
        .openQueuePane: 118,
        .closeQueuePane: 0,
        // The window returns to the layout it had before the pane opened.
        .closeSidePane: 0,
        .selectPlaylistsTab: 120,
        // 8 of them go to the equatable wrapper of the page's header, and 6
        // to the page's container.
        .openPlaylist: 312,
        .backToPlaylists: 235,
        .openNewPlaylist: 148,
        // The list lays out the new playlist's row, which arrives before the
        // create returns and the pane opens the playlist's page. 6 of them go
        // to the page's container.
        .createPlaylist: 297,
        .playPlaylist: 0,
        .shufflePlaylist: 29,
        // One of them goes to the equatable wrapper of the page's header.
        .savePlaylist: 4,
        .deletePlaylist: 278,
        .playPlaylistEntry: 0,
        // 40 of them go to the row menu that offers Remove from playlist.
        .removePlaylistEntry: 70,
        .toggleQueueFromViewMenu: 82,
        .toggleQueueWithShortcut: 82,
        // The insert line and the dragged copy are in two overlays of the
        // list, which answer them as the line shows and goes.
        .movePlaylistEntry: 24,
        .dropTracksOnPlaylist: 0,
        // The insert line answers most of them as it shows, moves and goes,
        // and the added rows the rest.
        .dropTracksIntoPlaylist: 57,
        .selectQueueTab: 55,
        .resumeFromQueueCard: 0,
        .pauseFromQueueCard: 0,
        .goToNowPlayingFromQueue: 0,
        .openQueueCardMenu: 49,
        .playQueuedEntry: 114,
        .playQueuedEntryByDoubleClick: 55,
        .removeQueuedEntry: 59,
        .removeHoveredQueueEntry: 0,
        .reorderQueuedEntry: 3,
        .dropTracksOnEmptyQueue: 168,
        .showUpcomingFailureDetails: 8,
        .retryUpcoming: 72,
        .clearUpNext: 2,
        .clearPlayingFrom: 0,
        .turnOnQueueShuffle: 0,
        .turnOffQueueShuffle: 0,
        .cancelPlaylistEdit: 0,
        // Repeats count from 404 to 456.
        .cancelNewPlaylist: 456,
        // The sheet's fields lay out once as it opens.
        .newPlaylistWithTrack: 466,
        .showPlaylistReadFailure: 68,
        .openListedTrackMenu: 39,
        .saveListedTrackAs: 59,
        .dropTracksOnQueueButton: 0,
        .refuseDropOnQueueButton: 0,
    ]
}
