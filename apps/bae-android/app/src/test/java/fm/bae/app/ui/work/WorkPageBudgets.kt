package fm.bae.app.ui.work

/**
 * The work budgets of a work's page, its recordings' menu and a part in an album's details: each interaction's measured
 * counts.
 */
internal object WorkPageBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidPersonPage", Interaction.CLOSE_WORK, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_WORK, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.CLOSE_WORK, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidMenu", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 7, CLOSED_PAGE_MENUS_RUN_WITH_PAGE),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.OPEN_ALBUM_FROM_WORK, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_WORK, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception(
                "AndroidTrackRow",
                Interaction.PLAY_RECORDING,
                Work.COMPOSITIONS,
                2,
                "The selected recording gains its playing mark.",
            ),
            WorkBudgets.Exception("AndroidSheetBody", Interaction.OPEN_RECORDING_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("WorkDetailContent", Interaction.SCROLL_WORK, Work.PLACEMENTS, 14, PLACED_TWICE_AS_SWIPE_STARTS),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.OPEN_ADD_RECORDING_TO_PLAYLIST, 37, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.OPEN_RECORDING_CREDITS, 36, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.OPEN_RECORDING_MENU, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_RECORDING_NEXT, 5, MENU_THEN_SNACKBAR_REPLACES_ANOTHER),
            WorkBudgets.FrameException(Interaction.QUEUE_RECORDING, 5, MENU_THEN_SNACKBAR_REPLACES_ANOTHER),
            WorkBudgets.FrameException(Interaction.SCROLL_WORK, 13, FLING_FRAMES),
        )
}
