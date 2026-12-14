package fm.bae.app.ui.work

/**
 * The work budgets of a play, a pause, a resume and the player's and the queue's interactions: each interaction's
 * measured counts, with why each is over the default.
 */
internal object PlayerBudgets {
    private const val PLAYBACK_MOVES_ON =
        "the fixture's one-second tracks play in real time, so a track may change during the interaction and the count " +
            "differs from run to run"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidSeekBar", Interaction.NEXT_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.NEXT_TRACK, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("SeekLineView", Interaction.NEXT_TRACK, Work.MEASURES, 3, MEASURED),
            WorkBudgets.Exception("AndroidFullPlayer", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("AndroidFullPlayerContainer", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 16, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("ExpandedPlayer", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSheet", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 58, MEASURED),
            WorkBudgets.Exception("QueueScreen", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 29, MEASURED),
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
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.PREVIOUS_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", Interaction.PREVIOUS_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PREVIOUS_TRACK, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PREVIOUS_TRACK, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("SeekLineView", Interaction.PREVIOUS_TRACK, Work.MEASURES, 4, MEASURED),
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidMenuAction", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 27, MEASURED),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 27, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 114, MEASURED),
            WorkBudgets.Exception("QueueScreen", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 55, MEASURED),
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 2, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception(
                "AndroidNowPlayingBarContainer",
                Interaction.SKIP_TO_QUEUE_ENTRY,
                Work.COMPOSITIONS,
                3,
                PLAYBACK_MOVES_ON,
            ),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 2, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 3, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.SKIP_TO_QUEUE_ENTRY, Work.MEASURES, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.SKIP_TO_QUEUE_ENTRY, Work.PLACEMENTS, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 3, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.SKIP_TO_QUEUE_ENTRY, Work.MEASURES, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.SKIP_TO_QUEUE_ENTRY, Work.PLACEMENTS, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("PlaybackProgressView", Interaction.SKIP_TO_QUEUE_ENTRY, Work.MEASURES, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("PlaybackProgressView", Interaction.SKIP_TO_QUEUE_ENTRY, Work.PLACEMENTS, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("QueueScreen", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 2, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("SeekLineView", Interaction.SKIP_TO_QUEUE_ENTRY, Work.MEASURES, 7, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("SeekLineView", Interaction.SKIP_TO_QUEUE_ENTRY, Work.PLACEMENTS, 5, PLAYBACK_MOVES_ON),
            WorkBudgets.Exception("TrackTexts", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 24, PLAYBACK_MOVES_ON),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.COLLAPSE_FULL_PLAYER, 16, MEASURED),
            WorkBudgets.FrameException(Interaction.NEXT_TRACK, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_FULL_PLAYER, 42, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_QUEUE, 40, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_ALBUM_TRACK, 8, MEASURED),
            WorkBudgets.FrameException(Interaction.PREVIOUS_TRACK, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.REMOVE_FROM_QUEUE, 33, MEASURED),
            WorkBudgets.FrameException(Interaction.SKIP_TO_QUEUE_ENTRY, 7, PLAYBACK_MOVES_ON),
        )
}
