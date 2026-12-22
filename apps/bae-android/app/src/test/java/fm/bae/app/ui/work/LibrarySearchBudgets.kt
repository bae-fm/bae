package fm.bae.app.ui.work

/** The work budgets of the library's search bar and results: each interaction's measured counts. */
internal object LibrarySearchBudgets {
    private const val MEASURED = "the count measured in this interaction; no reason for work over the default is known"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.BACK_FROM_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("Artwork", Interaction.BACK_FROM_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("ImageSlot", Interaction.BACK_FROM_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.CLEAR_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("Artwork", Interaction.CLEAR_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("ImageSlot", Interaction.CLEAR_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.CLOSE_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("Artwork", Interaction.CLOSE_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("ImageSlot", Interaction.CLOSE_SEARCH, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("AndroidSearchResults", Interaction.TYPE_SEARCH, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception(
                "AndroidSearchResults",
                Interaction.TYPE_SEARCH_WITHOUT_RESULTS,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
            WorkBudgets.Exception(
                "AndroidSearchResults",
                Interaction.TYPE_SEARCH_AFTER_A_RESULT,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.OPEN_SEARCH_COMPOSER, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_SEARCH_COMPOSER, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_SEARCH_COMPOSER, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidMenu", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 3, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.OPEN_SEARCH_ARTIST, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_SEARCH_ARTIST, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_SEARCH_ARTIST, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.OPEN_SEARCH_COMPOSER, 6, EACH_ANSWER_A_FRAME),
            WorkBudgets.FrameException(Interaction.OPEN_SEARCH_TRACK_MENU, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_SEARCH_TRACK, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_SEARCH_ARTIST, 6, EACH_ANSWER_A_FRAME),
        )
}
