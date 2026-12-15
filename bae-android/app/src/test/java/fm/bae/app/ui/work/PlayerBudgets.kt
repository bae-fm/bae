package fm.bae.app.ui.work

/**
 * The work budgets of a play, a pause, a resume and the player's and the queue's interactions: each interaction's
 * measured counts, with why each is over the default.
 */
internal object PlayerBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidFullPlayer", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("AndroidFullPlayerContainer", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("ExpandedPlayer", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.OPEN_FULL_PLAYER, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 29, MEASURED),
            WorkBudgets.Exception("QueueScreen", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.OPEN_QUEUE, Work.COMPOSITIONS, 29, MEASURED),
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 3, ROW_MENU_AND_QUEUE_ROW_MENU),
            WorkBudgets.Exception("AndroidMenuAction", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 17, MEASURED),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 17, OPEN_MENU_RUNS_WITH_ITS_ROW),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 56, MEASURED),
            WorkBudgets.Exception("QueueScreen", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 55, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.COLLAPSE_FULL_PLAYER, 16, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_FULL_PLAYER, 42, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_QUEUE, 41, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.REMOVE_FROM_QUEUE, 31, MEASURED),
        )
}
