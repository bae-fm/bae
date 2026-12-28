package fm.bae.app.ui.work

/** The work budgets of the library's header, ⋮ menu and album grid: each interaction's measured counts. */
internal object LibraryBrowseBudgets {
    private const val MEASURED = "the count measured in this interaction; no reason for work over the default is known"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("LibraryPageContent", Interaction.PULL_TO_RETRY_SYNC, Work.COMPOSITIONS, 2, RETRY_STARTS_AND_ENDS),
            WorkBudgets.Exception("RetryIndicator", Interaction.PULL_TO_RETRY_SYNC, Work.COMPOSITIONS, 3, RETRY_STARTS_AND_ENDS),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.OPEN_GROUP_ARTIST, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_GROUP_ARTIST, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_GROUP_ARTIST, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.OPEN_PINNED_ARTIST, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_PINNED_ARTIST, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_PINNED_ARTIST, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.SHOW_ALBUMS, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SHOW_ALBUMS, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.SHOW_ALBUMS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.SHOW_ALBUMS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("Artwork", Interaction.SHOW_ALBUMS, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("ImageSlot", Interaction.SHOW_ALBUMS, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SHOW_ARTISTS, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.SHOW_ARTISTS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.SHOW_ARTISTS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SHOW_COMPOSERS, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.SHOW_COMPOSERS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.SHOW_COMPOSERS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenu", Interaction.RETURN_TO_FAILED_LIST, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.RETURN_TO_FAILED_LIST, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.RETURN_TO_FAILED_LIST, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.OPEN_SEARCH_SHORTCUT, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("Artwork", Interaction.OPEN_SEARCH_SHORTCUT, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("ImageSlot", Interaction.OPEN_SEARCH_SHORTCUT, Work.COMPOSITIONS, 10, CARD_FOR_EACH_SQUARE),
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.SORT_ALBUMS, Work.COMPOSITIONS, 8, ANOTHER_ALBUM_AT_EACH_PLACE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SORT_ALBUMS, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.SORT_ALBUMS, Work.COMPOSITIONS, 10, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.SORT_ALBUMS, Work.COMPOSITIONS, 6, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SORT_ARTISTS, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.SORT_ARTISTS, Work.COMPOSITIONS, 7, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.SORT_ARTISTS, Work.COMPOSITIONS, 4, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SORT_COMPOSERS, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.SORT_COMPOSERS, Work.COMPOSITIONS, 8, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenuItem", Interaction.SORT_COMPOSERS, Work.COMPOSITIONS, 5, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenu", Interaction.GROUP_BY_ARTIST, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.GROUP_BY_ARTIST, Work.COMPOSITIONS, 9, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("GroupByArtistItem", Interaction.GROUP_BY_ARTIST, Work.COMPOSITIONS, 2, ITEM_SHOWS_CHOICE),
            WorkBudgets.Exception("AndroidMenu", Interaction.SHUFFLE_LIBRARY, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidAlbumTile", Interaction.REVERSE_ALBUM_SORT, Work.COMPOSITIONS, 8, ANOTHER_ALBUM_AT_EACH_PLACE),
            WorkBudgets.Exception("AndroidMenu", Interaction.REVERSE_ALBUM_SORT, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenu", Interaction.REVERSE_ARTIST_SORT, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenu", Interaction.REVERSE_COMPOSER_SORT, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception(
                "StayAtTop",
                Interaction.SYNC_ALBUMS_ABOVE_THE_GRID,
                Work.COMPOSITIONS,
                5,
                "the grid composes again for the count, for the rows and for the window core moves, and reads its first card each time",
            ),
            WorkBudgets.Exception("CollapsingTitle", Interaction.SCROLL_ARTISTS, Work.MEASURES, 14, TITLE_WIDENS_AS_HEADING_SHRINKS),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.SCROLL_ALBUMS, 18, HEADING_SHRINKS),
            WorkBudgets.FrameException(
                Interaction.SHOW_ALBUMS,
                5,
                "the grid lays out its kept rows at the choice, and again as the new reads replace them, since its " +
                    "measure reads its cards' names",
            ),
            WorkBudgets.FrameException(Interaction.SHOW_ARTISTS, 7, MEASURED),
            WorkBudgets.FrameException(Interaction.SCROLL_ARTISTS, 12, HEADING_SHRINKS),
            WorkBudgets.FrameException(Interaction.SHOW_COMPOSERS, 7, MEASURED),
            WorkBudgets.FrameException(
                Interaction.RETURN_TO_FAILED_LIST,
                6,
                "the menu opens over three frames, the choice draws the failed read's notice again, the heading lays " +
                    "out once more, and the rows replace the notice when the new reads answer",
            ),
            WorkBudgets.FrameException(Interaction.SORT_ALBUMS, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.SORT_ARTISTS, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.SORT_COMPOSERS, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.GROUP_BY_ARTIST, 16, HEADING_SHRINKS),
            WorkBudgets.FrameException(Interaction.SHUFFLE_LIBRARY, 7, MEASURED),
            WorkBudgets.FrameException(Interaction.REVERSE_ALBUM_SORT, 6, MEASURED),
            WorkBudgets.FrameException(Interaction.REVERSE_ARTIST_SORT, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.REVERSE_COMPOSER_SORT, 5, MEASURED),
        )
}
