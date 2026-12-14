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
            WorkBudgets.Exception("AlbumBarActions", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("AndroidMenu", Interaction.GO_TO_SEARCH_TRACK_ALBUM, Work.COMPOSITIONS, 3, TRACK_MENU_AND_PAGE_MENU),
            WorkBudgets.Exception(
                "ReleaseDetailsBlock",
                Interaction.GO_TO_SEARCH_TRACK_ALBUM,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_DETAILS_ANSWER,
            ),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_SEARCH_ALBUM, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_SEARCH_ARTIST, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_SEARCH_ARTIST, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_SEARCH_ARTIST, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_SEARCH_COMPOSER, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_SEARCH_COMPOSER, Work.COMPOSITIONS, 6, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_SEARCH_COMPOSER, Work.COMPOSITIONS, 2, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_SEARCH_TRACK, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("WorkDetailScreen", Interaction.OPEN_SEARCH_WORK, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 10, TWO_FORMS),
            WorkBudgets.Exception("AndroidNowPlayingBar", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception(
                "AndroidNowPlayingBarContainer",
                Interaction.PLAY_SEARCH_TRACK,
                Work.COMPOSITIONS,
                2,
                VARIES_WITH_THE_FRAMES,
            ),
            WorkBudgets.Exception("AndroidNowPlayingTrack", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 6, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTransport", Interaction.PLAY_SEARCH_TRACK, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception(
                "NowPlayingTransportButtons",
                Interaction.PLAY_SEARCH_TRACK,
                Work.COMPOSITIONS,
                3,
                VARIES_WITH_THE_FRAMES,
            ),
            WorkBudgets.Exception("SearchResultsScreen", Interaction.TYPE_SEARCH, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception(
                "SearchResultsScreen",
                Interaction.TYPE_SEARCH_WITHOUT_RESULTS,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.OPEN_SEARCH_TRACK_MENU, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_SEARCH_TRACK, 6, VARIES_WITH_THE_FRAMES),
        )
}
