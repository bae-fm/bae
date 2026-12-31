package fm.bae.app.ui.work

/**
 * The work budgets of the interactions on an album's page: each interaction's counts measured on the fake core, with
 * why each is over the default.
 */
internal object AlbumDetailBudgets {
    private const val CHOICE_THEN_SAVED_RATING =
        "the heart shows the person's choice at once and runs again as the saved rating answers with who hearts the album"
    private const val RING_MOVES = "the thumbnail that gains the ring and the one that loses it each run"
    private const val QUESTION_THEN_ANSWER = "the question closes at once and the line shows as the unpin answers"
    private const val ARC_SLIDES =
        "Compose places the arc's AndroidView on the gallery's loading page again in each frame of that page's slide"
    private const val COVER_THEN_PICTURES = "the lightbox opens on the cover and runs again as core answers with the release's pictures"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("ArtistYearAndRating", Interaction.HEART_ALBUM, Work.COMPOSITIONS, 2, CHOICE_THEN_SAVED_RATING),
            WorkBudgets.Exception("ArtistYearAndRating", Interaction.UNHEART_ALBUM, Work.COMPOSITIONS, 2, CHOICE_THEN_SAVED_RATING),
            WorkBudgets.Exception("GalleryThumbnail", Interaction.OPEN_GALLERY, Work.COMPOSITIONS, 4, THUMBNAIL_RUNS_AS_PICTURE_DECODES),
            WorkBudgets.Exception("GalleryThumbnail", Interaction.PICK_GALLERY_THUMBNAIL, Work.COMPOSITIONS, 2, RING_MOVES),
            WorkBudgets.Exception("LightboxFace", Interaction.OPEN_GALLERY, Work.COMPOSITIONS, 2, COVER_THEN_PICTURES),
            WorkBudgets.Exception("AndroidSheetBody", Interaction.OPEN_TRACK_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.PICK_RELEASE, Work.COMPOSITIONS, 2, PICK_THEN_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageColumn", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 2, PRIMARY_ANSWERS_ONE_AT_A_TIME),
            WorkBudgets.Exception(
                "AndroidAlbumPage",
                Interaction.SET_PRIMARY_RELEASE,
                Work.COMPOSITIONS,
                2,
                PRIMARY_ANSWERS_ONE_AT_A_TIME,
            ),
            WorkBudgets.Exception(
                "ReleaseUnpinShown",
                AlbumPinInteraction.UNPIN_ALBUM_THAT_RAN_ON_NOTHING,
                Work.COMPOSITIONS,
                2,
                QUESTION_THEN_ANSWER,
            ),
            WorkBudgets.Exception("AlbumLoaded", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 2, PRIMARY_ANSWERS_ONE_AT_A_TIME),
            WorkBudgets.Exception(
                "AndroidAlbumPageContent",
                Interaction.SET_PRIMARY_RELEASE,
                Work.COMPOSITIONS,
                2,
                PRIMARY_ANSWERS_ONE_AT_A_TIME,
            ),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ADD_ALBUM_TO_QUEUE, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.ADD_TRACK_TO_QUEUE, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.ASK_TO_DELETE_ALBUM, 3, MEASURED),
            WorkBudgets.FrameException(AlbumPinInteraction.ASK_TO_UNPIN, 3, MEASURED),
            WorkBudgets.FrameException(AlbumPinInteraction.CANCEL_FAILED_ALBUM_PIN, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.HEART_ALBUM, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_ALBUM_OPTIONS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_CATALOG_LINK_WITH_NO_APP, 13, NOTICE_SCROLLS_INTO_VIEW),
            WorkBudgets.FrameException(Interaction.OPEN_DISCOGS_NOTICE_WITH_NO_APP, 12, NOTICE_SCROLLS_INTO_VIEW),
            WorkBudgets.FrameException(Interaction.OPEN_GALLERY, 6, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_RATING_SHEET, 36, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_RELEASE_SHEET, 32, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_TRACK_CREDITS, 36, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_TRACK_MENU, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_GALLERY_THUMBNAIL, 16, ARC_SLIDES),
            WorkBudgets.FrameException(Interaction.PLAY_ALBUM_NEXT, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_TRACK_FROM_MENU, 5, MENU_THEN_PLAYING_BAR_SNACKBAR_AND_ROWS),
            WorkBudgets.FrameException(Interaction.PLAY_TRACK_NEXT, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.SET_PRIMARY_RELEASE, 5, MEASURED),
            WorkBudgets.FrameException(
                AlbumPinInteraction.SHOW_ALBUM_PIN_FAILURE_DETAILS,
                2,
                DIALOG_THEN_THE_LIST_BEHIND_IT,
            ),
            WorkBudgets.FrameException(Interaction.SWIPE_GALLERY_PICTURE, 16, ARC_SLIDES),
            WorkBudgets.FrameException(Interaction.SHUFFLE_ALBUM, 5, MENU_THEN_PLAYING_BAR_SNACKBAR_AND_ROWS),
            WorkBudgets.FrameException(Interaction.UNHEART_ALBUM, 4, MEASURED),
        )
}
