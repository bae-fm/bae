package fm.bae.app.ui.work

/**
 * The work budgets of a play, a pause, a resume and the player's and the queue's interactions: each interaction's
 * measured counts, with why each is over the default.
 */
internal object PlayerBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", Interaction.DRAG_QUEUE_ENTRY, Work.COMPOSITIONS, 2, DRAG_OPENS_AND_CLOSES_THE_ROW_MENU),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.DRAG_QUEUE_ENTRY, Work.COMPOSITIONS, 17, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception("QueueEntryRow", Interaction.DRAG_QUEUE_ENTRY, Work.COMPOSITIONS, 4, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 3, ROW_MENU_AND_QUEUE_ROW_MENU),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 22, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception("QueueEntryRow", Interaction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 9, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 8, MEASURED),
            WorkBudgets.Exception("QueueEntryRow", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 7, MEASURED),
            WorkBudgets.Exception("TrackTexts", Interaction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 3, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.COLLAPSE_FULL_PLAYER, 16, MEASURED),
            WorkBudgets.FrameException(Interaction.DRAG_QUEUE_ENTRY, 30, DRAG_OPENS_AND_CLOSES_THE_ROW_MENU),
            WorkBudgets.FrameException(Interaction.OPEN_FULL_PLAYER, 40, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_QUEUE, 40, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.REMOVE_FROM_QUEUE, 29, MEASURED),
            WorkBudgets.FrameException(Interaction.SKIP_TO_QUEUE_ENTRY, 27, MEASURED),
        )
}
