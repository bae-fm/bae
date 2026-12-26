package fm.bae.app.ui.work

/**
 * The work budgets of a play, a pause, a resume and the player's and the queue's interactions: each interaction's
 * measured counts, with why each is over the default.
 */
internal object PlayerBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.DRAG_QUEUE_ENTRY,
                Work.COMPOSITIONS,
                2,
                DRAG_OPENS_AND_CLOSES_THE_ROW_MENU,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.DRAG_QUEUE_ENTRY,
                Work.COMPOSITIONS,
                17,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception("QueueEntryRow", QueueInteraction.DRAG_QUEUE_ENTRY, Work.COMPOSITIONS, 4, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.SCROLL_THE_QUEUE_DURING_A_DRAG,
                Work.COMPOSITIONS,
                15,
                EACH_ROW_THAT_RUNS_RUNS_ITS_MENU,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.SCROLL_THE_QUEUE_DURING_A_DRAG,
                Work.COMPOSITIONS,
                24,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.DRAG_THE_TOP_QUEUE_TRACK_DOWN,
                Work.COMPOSITIONS,
                2,
                DRAG_OPENS_AND_CLOSES_THE_ROW_MENU,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.DRAG_THE_TOP_QUEUE_TRACK_DOWN,
                Work.COMPOSITIONS,
                28,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "QueueEntryRow",
                QueueInteraction.DRAG_THE_TOP_QUEUE_TRACK_DOWN,
                Work.COMPOSITIONS,
                8,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.DRAG_A_QUEUE_TRACK_AS_TRACKS_COME_ABOVE,
                Work.COMPOSITIONS,
                12,
                ROWS_MOVE_PAST_THE_KEY_LOOKUP,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.DRAG_A_QUEUE_TRACK_AS_TRACKS_COME_ABOVE,
                Work.COMPOSITIONS,
                33,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "QueueEntryRow",
                QueueInteraction.DRAG_A_QUEUE_TRACK_AS_TRACKS_COME_ABOVE,
                Work.COMPOSITIONS,
                14,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.DRAG_A_QUEUE_TRACK_TOUCHED_BEFORE_A_SYNC,
                Work.COMPOSITIONS,
                2,
                DRAG_OPENS_AND_CLOSES_THE_ROW_MENU,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.DRAG_A_QUEUE_TRACK_TOUCHED_BEFORE_A_SYNC,
                Work.COMPOSITIONS,
                21,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "QueueEntryRow",
                QueueInteraction.DRAG_A_QUEUE_TRACK_TOUCHED_BEFORE_A_SYNC,
                Work.COMPOSITIONS,
                2,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.DROP_A_QUEUE_TRACK_AT_THE_TOP,
                Work.COMPOSITIONS,
                2,
                DRAG_OPENS_AND_CLOSES_THE_ROW_MENU,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.DROP_A_QUEUE_TRACK_AT_THE_TOP,
                Work.COMPOSITIONS,
                24,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "QueueEntryRow",
                QueueInteraction.DROP_A_QUEUE_TRACK_AT_THE_TOP,
                Work.COMPOSITIONS,
                6,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.DROP_A_QUEUE_TRACK_THAT_FAILS_TO_MOVE,
                Work.COMPOSITIONS,
                3,
                FAILED_MOVE_PUTS_THE_ROWS_BACK,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.DROP_A_QUEUE_TRACK_THAT_FAILS_TO_MOVE,
                Work.COMPOSITIONS,
                29,
                FAILED_MOVE_PUTS_THE_ROWS_BACK,
            ),
            WorkBudgets.Exception(
                "QueueEntryRow",
                QueueInteraction.DROP_A_QUEUE_TRACK_THAT_FAILS_TO_MOVE,
                Work.COMPOSITIONS,
                11,
                FAILED_MOVE_PUTS_THE_ROWS_BACK,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                QueueInteraction.LET_GO_OF_A_LIFTED_QUEUE_TRACK,
                Work.COMPOSITIONS,
                8,
                EACH_ROW_THAT_RUNS_RUNS_ITS_MENU,
            ),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.LET_GO_OF_A_LIFTED_QUEUE_TRACK,
                Work.COMPOSITIONS,
                14,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception("AndroidMenu", QueueInteraction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 3, ROW_MENU_AND_QUEUE_ROW_MENU),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                QueueInteraction.REMOVE_FROM_QUEUE,
                Work.COMPOSITIONS,
                22,
                DRAG_HANDLE_READS_DRAG_STATE,
            ),
            WorkBudgets.Exception("QueueEntryRow", QueueInteraction.REMOVE_FROM_QUEUE, Work.COMPOSITIONS, 9, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception("AndroidNowPlayingBarContainer", QueueInteraction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidTrackRow", QueueInteraction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 8, MEASURED),
            WorkBudgets.Exception("QueueEntryRow", QueueInteraction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 7, MEASURED),
            WorkBudgets.Exception("TrackTexts", QueueInteraction.SKIP_TO_QUEUE_ENTRY, Work.COMPOSITIONS, 3, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.COLLAPSE_FULL_PLAYER, 16, MEASURED),
            WorkBudgets.FrameException(QueueInteraction.DRAG_A_QUEUE_TRACK_AS_TRACKS_COME_ABOVE, 36, DRAG_OPENS_AND_CLOSES_THE_ROW_MENU),
            WorkBudgets.FrameException(
                QueueInteraction.DRAG_A_QUEUE_TRACK_TOUCHED_BEFORE_A_SYNC,
                30,
                DRAG_OPENS_AND_CLOSES_THE_ROW_MENU,
            ),
            WorkBudgets.FrameException(QueueInteraction.DRAG_QUEUE_ENTRY, 32, DRAG_REPORTS_THE_KEPT_ROW),
            WorkBudgets.FrameException(QueueInteraction.DRAG_THE_TOP_QUEUE_TRACK_DOWN, 83, CORE_MOVES_THE_KEPT_ROW),
            WorkBudgets.FrameException(QueueInteraction.DROP_A_QUEUE_TRACK_AT_THE_TOP, 27, CORE_MOVES_THE_KEPT_ROW),
            WorkBudgets.FrameException(QueueInteraction.DROP_A_QUEUE_TRACK_THAT_FAILS_TO_MOVE, 26, DRAG_AND_SCROLL_STEP_BY_FRAME),
            WorkBudgets.FrameException(
                QueueInteraction.LET_GO_OF_A_LIFTED_QUEUE_TRACK,
                11,
                LIFT_OPENS_THE_ROW_MENU_AND_LETTING_GO_SETS_IT_DOWN,
            ),
            WorkBudgets.FrameException(Interaction.OPEN_FULL_PLAYER, 40, MEASURED),
            WorkBudgets.FrameException(QueueInteraction.OPEN_QUEUE, 40, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(QueueInteraction.REMOVE_FROM_QUEUE, 29, MEASURED),
            WorkBudgets.FrameException(QueueInteraction.SCROLL_PAST_A_SCREEN_DURING_A_QUEUE_MOVE, 40, ROWS_FADE_IN_AFTER_THE_MOVE),
            WorkBudgets.FrameException(QueueInteraction.SCROLL_THE_QUEUE_DURING_A_DRAG, 25, DRAG_AND_SCROLL_STEP_BY_FRAME),
            WorkBudgets.FrameException(QueueInteraction.SKIP_TO_QUEUE_ENTRY, 27, MEASURED),
        )
}
