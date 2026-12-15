package fm.bae.app.ui.work

/**
 * The work budgets of a play, a pause, a resume and the player's and the queue's interactions: each interaction's
 * measured counts, with why each is over the default.
 */
internal object PlayerBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 3, ROW_MENU_AND_QUEUE_ROW_MENU),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 22, DRAG_HANDLE_READS_DRAG_STATE),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.COLLAPSE_FULL_PLAYER, 16, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_FULL_PLAYER, 42, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_QUEUE, 41, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.REMOVE_FROM_QUEUE, 31, MEASURED),
        )
}
