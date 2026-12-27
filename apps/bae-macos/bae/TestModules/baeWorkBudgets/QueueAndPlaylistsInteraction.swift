/// What the person does with the queue and the playlists.
enum QueueAndPlaylistsInteraction: Hashable, Sendable {
    /// Escape closes Edit playlist.
    case cancelPlaylistEdit
    /// A right click on a picked row of a track list opens its menu.
    case openListedTrackMenu
    /// Drop picked tracks on the now playing bar's Queue button.
    case dropTracksOnQueueButton
    /// Drop tracks that cannot be read on the Queue button, which shows why.
    case refuseDropOnQueueButton
    /// New playlist… in a track menu's Add to playlist opens the New playlist
    /// sheet.
    case newPlaylistWithTrack
    /// Details… in a track menu's Add to playlist, after the playlists could
    /// not be read, shows why in an alert.
    case showPlaylistReadFailure
    /// Cancel on the New playlist sheet closes it.
    case cancelNewPlaylist
    /// Save as… in a playlist row's menu opens the save panel.
    case saveListedTrackAs
    /// Drop albums from the grid on the now playing bar's Queue button.
    case dropAlbumsOnQueueButton
    /// Press Queue while the side pane is closed.
    case openQueuePane
    /// Press Queue while the side pane is open.
    case closeQueuePane
    /// Press Close in the side pane.
    case closeSidePane
    /// Select Playlists in the side pane.
    case selectPlaylistsTab
    /// Select Queue in the side pane.
    case selectQueueTab
    /// Click a playlist in the side pane's list.
    case openPlaylist
    /// Press Back to Playlists over a playlist's page.
    case backToPlaylists
    /// Press New playlist… over the list of playlists.
    case openNewPlaylist
    /// Type a name in the New playlist sheet and press Create.
    case createPlaylist
    /// Press Play on a playlist's page.
    case playPlaylist
    /// Choose Shuffle in a playlist's options.
    case shufflePlaylist
    /// Change a playlist's name in its Edit playlist sheet and press Save.
    case savePlaylist
    /// Choose Delete playlist… and confirm.
    case deletePlaylist
    /// Double-click an entry of a playlist.
    case playPlaylistEntry
    /// Choose Remove from playlist in an entry's menu.
    case removePlaylistEntry
    /// A drag of an entry of the open playlist to another place moves it.
    case movePlaylistEntry
    /// Tracks dragged from the window onto a playlist in the side pane's list
    /// are added to its end.
    case dropTracksOnPlaylist
    /// Tracks dragged from the window onto the open playlist's entries are
    /// added where they are dropped.
    case dropTracksIntoPlaylist
    /// Press Play in the queue’s now playing card.
    case resumeFromQueueCard
    /// Press Pause in the queue’s now playing card.
    case pauseFromQueueCard
    /// Click the playing track in the queue’s now playing card.
    case goToNowPlayingFromQueue
    /// A right click on the queue's now playing card opens the track's menu.
    case openQueueCardMenu
    /// Choose Play in a queued track’s menu.
    case playQueuedEntry
    /// A double-click on a queue row skips to its entry.
    case playQueuedEntryByDoubleClick
    /// Choose Remove from queue in a queued track’s menu.
    case removeQueuedEntry
    /// A click on Remove in the hovered queue row removes its entry.
    case removeHoveredQueueEntry
    /// Drag a queued track to a new place in Up next.
    case reorderQueuedEntry
    /// Drop dragged tracks on the queue that says it is empty.
    case dropTracksOnEmptyQueue
    /// Click Details where the queue says it couldn't read the rest of what's
    /// playing from.
    case showUpcomingFailureDetails
    /// Click Retry where the queue says it couldn't read the rest of what's
    /// playing from.
    case retryUpcoming
    /// Press Clear in Up next.
    case clearUpNext
    /// Press Clear in the queue’s Playing from section.
    case clearPlayingFrom
    /// Turn shuffle on while the queue is open.
    case turnOnQueueShuffle
    /// Turn shuffle off while the queue is open.
    case turnOffQueueShuffle
    /// Toggle Queue in the View menu opens the side pane on the queue.
    case toggleQueueFromViewMenu
    /// The Toggle Queue shortcut opens the side pane on the queue.
    case toggleQueueWithShortcut
}
