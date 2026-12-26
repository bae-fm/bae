package fm.bae.app.ui.work

/** The work budgets of the playlists' interactions: each interaction's measured counts, with why each is over the default. */
internal object PlaylistBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", Interaction.ASK_DELETE_PLAYLIST, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception(
                "PageDeletionConfirmation",
                Interaction.CANCEL_DELETE_PLAYLIST,
                Work.COMPOSITIONS,
                2,
                DELETE_CONFIRMATION_OPENS_AND_CLOSES,
            ),
            WorkBudgets.Exception(
                "LibraryPageContent",
                Interaction.DELETE_PLAYLIST,
                Work.COMPOSITIONS,
                2,
                LIST_RETURNS_WITH_CAN_CREATE_READ,
            ),
            WorkBudgets.Exception(
                "PageDeletionConfirmation",
                Interaction.DELETE_PLAYLIST,
                Work.COMPOSITIONS,
                2,
                DELETE_CONFIRMATION_OPENS_AND_CLOSES,
            ),
            WorkBudgets.Exception(
                "PlaylistListContent",
                Interaction.DELETE_PLAYLIST,
                Work.COMPOSITIONS,
                2,
                LIST_RETURNS_WITH_CAN_CREATE_READ,
            ),
            WorkBudgets.Exception("PlaylistRows", Interaction.DELETE_PLAYLIST, Work.COMPOSITIONS, 2, LIST_SHOWS_LAST_ROWS_THEN_ANSWER),
            WorkBudgets.Exception("AndroidPlaylistsPlaylist", Interaction.DELETE_PLAYLIST, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidButton", Interaction.CREATE_PLAYLIST, Work.COMPOSITIONS, 3, PLAY_AFTER_CREATE),
            WorkBudgets.Exception(
                "AndroidPlaylistsPlaylist",
                Interaction.CREATE_PLAYLIST,
                Work.COMPOSITIONS,
                3,
                PAGE_OPENS_BEFORE_ITS_ANSWERS,
            ),
            WorkBudgets.Exception(
                "AndroidPlaylistsPlaylist",
                Interaction.OPEN_PLAYLIST,
                Work.COMPOSITIONS,
                3,
                PAGE_OPENS_BEFORE_ITS_ANSWERS,
            ),
            WorkBudgets.Exception("LibraryPageContent", Interaction.OPEN_PLAYLISTS, Work.COMPOSITIONS, 2, CAN_CREATE_ANSWERS),
            WorkBudgets.Exception("PlaylistListContent", Interaction.OPEN_PLAYLISTS, Work.COMPOSITIONS, 2, CAN_CREATE_ANSWERS),
            WorkBudgets.Exception("AndroidMenu", Interaction.OPEN_EDIT_PLAYLIST, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenu", Interaction.SHUFFLE_PLAYLIST, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception("AndroidMenu", Interaction.DRAG_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, DRAG_OPENS_AND_CLOSES_THE_ROW_MENU),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.DRAG_PLAYLIST_ENTRY, Work.COMPOSITIONS, 9, DRAG_HANDLE_READS_DRAG_STATE),
            WorkBudgets.Exception("PlaylistEntry", Interaction.DRAG_PLAYLIST_ENTRY, Work.COMPOSITIONS, 4, DRAGGED_ENTRY_LIFTS_AND_LANDS),
            WorkBudgets.Exception("AndroidMenu", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
            WorkBudgets.Exception(
                "PlaylistContent",
                Interaction.REMOVE_PLAYLIST_ENTRY,
                Work.COMPOSITIONS,
                2,
                HEAD_AND_ENTRIES_ANSWER_ONE_AFTER_THE_OTHER,
            ),
            WorkBudgets.Exception("PlaylistEntry", Interaction.REMOVE_PLAYLIST_ENTRY, Work.COMPOSITIONS, 3, HELD_ENTRY_LIFTS_AND_LANDS),
            WorkBudgets.Exception(
                "PlaylistPage",
                Interaction.REMOVE_PLAYLIST_ENTRY,
                Work.COMPOSITIONS,
                2,
                HEAD_AND_ENTRIES_ANSWER_ONE_AFTER_THE_OTHER,
            ),
            WorkBudgets.Exception(
                "AndroidPlaylistsPlaylist",
                Interaction.REMOVE_PLAYLIST_ENTRY,
                Work.COMPOSITIONS,
                2,
                HEAD_AND_ENTRIES_ANSWER_ONE_AFTER_THE_OTHER,
            ),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.DRAG_PLAYLIST_ENTRY, 30, DRAG_OPENS_AND_CLOSES_THE_ROW_MENU),
            WorkBudgets.FrameException(Interaction.ASK_DELETE_PLAYLIST, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.CANCEL_DELETE_PLAYLIST, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.MOVE_PLAYLIST_ENTRY_DOWN, 23, MEASURED),
            WorkBudgets.FrameException(Interaction.MOVE_PLAYLIST_ENTRY_UP, 23, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_ADD_TO_PLAYLIST, 39, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_EDIT_PLAYLIST, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_NEW_PLAYLIST, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_NEW_PLAYLIST_FROM_SHEET, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_PLAYLISTS, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.REMOVE_PLAYLIST_ENTRY, 30, MEASURED),
            WorkBudgets.FrameException(Interaction.SHUFFLE_PLAYLIST, 7, MENU_THEN_PLAYING_BAR_SNACKBAR_AND_ROWS),
        )
}
