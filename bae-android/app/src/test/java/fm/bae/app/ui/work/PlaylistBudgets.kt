package fm.bae.app.ui.work

/** The work budgets of the playlists' interactions: each interaction's measured counts, with why each is over the default. */
internal object PlaylistBudgets {
    private const val ANSWERS_IN_PARTS =
        "core's answers reach the page in one change or in two, so the count is one higher in some runs"
    private const val WRITE_RETURNS =
        "the moved order stays on screen until core's write returns, so the frames it takes differ from run to run"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", Interaction.ASK_DELETE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistOptionsMenu", Interaction.ASK_DELETE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PageDeletionShown", Interaction.CANCEL_DELETE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidButton", Interaction.CREATE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistScreen", Interaction.CREATE_PLAYLIST, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("LibraryPageContent", Interaction.DELETE_PLAYLIST, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("PageDeletionShown", Interaction.DELETE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistListContent", Interaction.DELETE_PLAYLIST, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.MOVE_PLAYLIST_ENTRY_DOWN, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.MOVE_PLAYLIST_ENTRY_UP, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("AndroidMenu", Interaction.OPEN_EDIT_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistOptionsMenu", Interaction.OPEN_EDIT_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.OPEN_PLAYLIST, Work.COMPOSITIONS, 12, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.OPEN_PLAYLIST, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("PlaylistScreen", Interaction.OPEN_PLAYLIST, Work.COMPOSITIONS, 3, ANSWERS_IN_PARTS),
            WorkBudgets.Exception("TrackTexts", Interaction.OPEN_PLAYLIST, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("LibraryPageContent", Interaction.OPEN_PLAYLISTS, Work.COMPOSITIONS, 2, CAN_CREATE_ANSWERS),
            WorkBudgets.Exception("PlaylistListContent", Interaction.OPEN_PLAYLISTS, Work.COMPOSITIONS, 2, CAN_CREATE_ANSWERS),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 10, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingTrack", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("NowPlayingTransportButtons", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 1, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.PLAY_PLAYLIST, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 10, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingTrack", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTransport", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("NowPlayingTransportButtons", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.PLAY_PLAYLIST_ENTRY, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidMenuAction", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 14, MEASURED),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 14, MEASURED),
            WorkBudgets.Exception("PlaylistContent", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 11, MEASURED),
            WorkBudgets.Exception("PlaylistPage", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistScreen", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidIconButton", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 10, MEASURED),
            WorkBudgets.Exception("AndroidMenu", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingTrack", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTransport", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("NowPlayingTransportButtons", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PlaylistEntry", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("PlaylistOptionsMenu", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_DELETE_PLAYLIST, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.CANCEL_DELETE_PLAYLIST, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.MOVE_PLAYLIST_ENTRY_DOWN, 63, WRITE_RETURNS),
            WorkBudgets.FrameException(Interaction.MOVE_PLAYLIST_ENTRY_UP, 63, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_ADD_TO_PLAYLIST, 39, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_EDIT_PLAYLIST, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_NEW_PLAYLIST, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_NEW_PLAYLIST_FROM_SHEET, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_PLAYLISTS, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_PLAYLIST, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_PLAYLIST_ENTRY, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.REMOVE_PLAYLIST_ENTRY, 30, MEASURED),
            WorkBudgets.FrameException(Interaction.SHUFFLE_PLAYLIST, 8, MEASURED),
        )
}
