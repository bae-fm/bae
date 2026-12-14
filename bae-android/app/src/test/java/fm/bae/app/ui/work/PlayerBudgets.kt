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
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidMenuAction", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 27, MEASURED),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 27, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 114, MEASURED),
            WorkBudgets.Exception("QueueScreen", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 55, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.COLLAPSE_FULL_PLAYER, 16, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_FULL_PLAYER, 42, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_QUEUE, 40, MEASURED),
            WorkBudgets.FrameException(Interaction.REMOVE_FROM_QUEUE, 33, MEASURED),
        )
}
