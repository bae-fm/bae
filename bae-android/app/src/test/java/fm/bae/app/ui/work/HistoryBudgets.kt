package fm.bae.app.ui.work

/** The work budgets of History's interactions: each interaction's measured counts, with why each is over the default. */
internal object HistoryBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", Interaction.OPEN_HISTORY, Work.COMPOSITIONS, 2, PERSON_MENU_AND_WHOSE_MENU),
            WorkBudgets.Exception(
                "AndroidMenu",
                Interaction.OPEN_HISTORY_WITH_A_PLAY,
                Work.COMPOSITIONS,
                3,
                PERSON_MENU_WHOSE_MENU_AND_ROW_MENU,
            ),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_PLAY_ALBUM, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_PLAY_ALBUM, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_PLAY_ALBUM, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_PLAY_ALBUM, Work.COMPOSITIONS, 6, MEASURED),
            WorkBudgets.Exception("BarSubjectTitle", Interaction.OPEN_PLAY_ALBUM, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_PLAY_ALBUM_FROM_MENU, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_PLAY_ALBUM_FROM_MENU, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_PLAY_ALBUM_FROM_MENU, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_PLAY_ALBUM_FROM_MENU, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception(
                "AndroidMenu",
                Interaction.OPEN_PLAY_ALBUM_FROM_MENU,
                Work.COMPOSITIONS,
                12,
                CLOSED_PAGE_MENUS_RUN_WITH_PAGE,
            ),
            WorkBudgets.Exception("BarSubjectTitle", Interaction.OPEN_PLAY_ALBUM_FROM_MENU, Work.COMPOSITIONS, 2, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.CHOOSE_WHOSE_PLAYS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_HISTORY, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_HISTORY_WITH_A_PLAY, 7, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_WHOSE_MENU, 2, MEASURED),
        )
}
