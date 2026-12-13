package fm.bae.app.ui.work

/** The work budgets of a play, a pause and a resume: each interaction's measured counts, with why each is over the default. */
internal object PlayerBudgets {
    private const val EMITS_NO_NODE = "emits no node that laid out in this interaction; the count measured as it ran"
    private const val MEASURED = "the count measured in this interaction; no reason for work over the default is known"

    val noRootNode: List<WorkBudgets.NoRootNode> =
        listOf(
            WorkBudgets.NoRootNode("AndroidSidePause", Interaction.PLAY_ALBUM_TRACK, 4, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("CastButton", Interaction.PLAY_ALBUM_TRACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("CastEndedLine", Interaction.PLAY_ALBUM_TRACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("NowPlayingBarControls", Interaction.PLAY_ALBUM_TRACK, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("NowPlayingTransportButtons", Interaction.PLAY_ALBUM_TRACK, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("PageBlock", Interaction.PLAY_ALBUM_TRACK, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("TrackTexts", Interaction.PLAY_ALBUM_TRACK, 11, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.PLAY_ALBUM_TRACK, 5, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("heldForMenu", Interaction.PLAY_ALBUM_TRACK, 11, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("liftsSnackbar", Interaction.PLAY_ALBUM_TRACK, 2, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("menuActionsForScreenReaders", Interaction.PLAY_ALBUM_TRACK, 11, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("opensMenuOnLongPress", Interaction.PLAY_ALBUM_TRACK, 11, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("rememberPositionColumnWidth", Interaction.PLAY_ALBUM_TRACK, 3, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidIconButton", Interaction.PAUSE_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidPlayPause", Interaction.PAUSE_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidTransport", Interaction.PAUSE_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("NowPlayingBarControls", Interaction.PAUSE_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("NowPlayingTransportButtons", Interaction.PAUSE_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.PAUSE_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidIconButton", Interaction.RESUME_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidPlayPause", Interaction.RESUME_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("AndroidTransport", Interaction.RESUME_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("NowPlayingBarControls", Interaction.RESUME_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("NowPlayingTransportButtons", Interaction.RESUME_PLAYBACK, 1, EMITS_NO_NODE),
            WorkBudgets.NoRootNode("color", Interaction.RESUME_PLAYBACK, 1, EMITS_NO_NODE),
        )

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AlbumDetailPage", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumLoaded", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumTrackRow", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 11, MEASURED),
            WorkBudgets.Exception("AndroidAlbumDetailContent", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 10, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingTrack", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidTrackLead", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 22, MEASURED),
            WorkBudgets.Exception("AndroidTransport", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("TrackListItemRow", Interaction.PLAY_ALBUM_TRACK, Work.COMPOSITIONS, 13, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(WorkBudgets.FrameException(Interaction.PLAY_ALBUM_TRACK, 8, MEASURED))
}
