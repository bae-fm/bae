package fm.bae.app.ui.work

/**
 * The work budgets of a work's page, its recordings' menu and a part in an album's details: each interaction's measured
 * counts.
 */
internal object WorkPageBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_WORK, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_WORK, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.CLOSE_WORK, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception(
                "AlbumBarActions",
                Interaction.GO_TO_RECORDING_ALBUM,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE,
            ),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception(
                "AlbumOptionsMenu",
                Interaction.GO_TO_RECORDING_ALBUM,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE,
            ),
            WorkBudgets.Exception("AlbumPageBody", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidMenu", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 7, CLOSED_PAGE_MENUS_RUN_WITH_PAGE),
            WorkBudgets.Exception(
                "BarSubjectTitle",
                Interaction.GO_TO_RECORDING_ALBUM,
                Work.COMPOSITIONS,
                2,
                TITLE_SHOWS_ONCE_HEADER_LEAVES,
            ),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.GO_TO_RECORDING_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception(
                "AlbumBarActions",
                Interaction.OPEN_ALBUM_FROM_WORK,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE,
            ),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_ALBUM_FROM_WORK, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception(
                "AlbumOptionsMenu",
                Interaction.OPEN_ALBUM_FROM_WORK,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE,
            ),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_WORK, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_ALBUM_FROM_WORK, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("WorkDetailScreen", Interaction.OPEN_PART_FROM_DETAILS, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("BarSubjectTitle", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, TITLE_SHOWS_ONCE_HEADER_LEAVES),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_RECORDING, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("AndroidSheet", Interaction.OPEN_RECORDING_CREDITS, Work.COMPOSITIONS, 3, CREDITS_SHEET_TWO_FORMS),
            WorkBudgets.Exception("AndroidSheetBody", Interaction.OPEN_RECORDING_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("TrackCreditsSheet", Interaction.OPEN_RECORDING_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("WorkDetailScreen", Interaction.OPEN_WORK_PART, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 10, TWO_FORMS),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("AndroidTransport", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("NowPlayingTransportButtons", Interaction.PLAY_RECORDING, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("WorkDetailContent", Interaction.SCROLL_WORK, Work.PLACEMENTS, 14, PLACED_TWICE_AS_SWIPE_STARTS),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.OPEN_ADD_RECORDING_TO_PLAYLIST, 37, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.OPEN_RECORDING_CREDITS, 36, SHEET_SLIDES_UP),
            WorkBudgets.FrameException(Interaction.OPEN_RECORDING_MENU, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_RECORDING, 6, MENU_THEN_PLAYBACK_STATES),
            WorkBudgets.FrameException(Interaction.PLAY_RECORDING_NEXT, 5, MENU_THEN_SNACKBAR),
            WorkBudgets.FrameException(Interaction.QUEUE_RECORDING, 5, MENU_THEN_SNACKBAR),
            WorkBudgets.FrameException(Interaction.SCROLL_WORK, 13, FLING_FRAMES),
        )
}
