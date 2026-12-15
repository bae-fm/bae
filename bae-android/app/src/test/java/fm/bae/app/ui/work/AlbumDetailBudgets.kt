package fm.bae.app.ui.work

/**
 * The work budgets of the interactions on an album's page: each interaction's measured counts, with why each is over
 * the default. A count that differs from run to run, as playback's do, is the highest seen.
 */
internal object AlbumDetailBudgets {
    private const val CHOICE_THEN_SAVED_RATING =
        "the heart shows the person's choice at once and runs again as the saved rating answers with who hearts " +
            "the album, and once between them when the write returns before that answer"
    private const val RING_MOVES = "the thumbnail that gains the ring and the one that loses it each run"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("ArtistYearAndRating", Interaction.HEART_ALBUM, Work.COMPOSITIONS, 3, CHOICE_THEN_SAVED_RATING),
            WorkBudgets.Exception("GalleryThumbnail", Interaction.OPEN_GALLERY, Work.COMPOSITIONS, 4, THUMBNAIL_RUNS_AS_PICTURE_DECODES),
            WorkBudgets.Exception("AndroidSheetBody", Interaction.OPEN_TRACK_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("GalleryThumbnail", Interaction.PICK_GALLERY_THUMBNAIL, Work.COMPOSITIONS, 2, RING_MOVES),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.PICK_RELEASE, Work.COMPOSITIONS, 2, PICK_THEN_PAGE_ANSWERS),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.PICK_RELEASE, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("AlbumDetailPage", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, PRIMARY_ANSWERS_ONE_AT_A_TIME),
            WorkBudgets.Exception(
                "AlbumDetailScreen",
                Interaction.SET_PRIMARY_RELEASE,
                Work.COMPOSITIONS,
                3,
                PRIMARY_ANSWERS_ONE_AT_A_TIME,
            ),
            WorkBudgets.Exception("AlbumLoaded", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, PRIMARY_ANSWERS_ONE_AT_A_TIME),
            WorkBudgets.Exception(
                "AndroidAlbumDetailContent",
                Interaction.SET_PRIMARY_RELEASE,
                Work.COMPOSITIONS,
                3,
                PRIMARY_ANSWERS_ONE_AT_A_TIME,
            ),
            WorkBudgets.Exception("Byline", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 2, CHOICES_AND_NAME_ANSWER_ONE_AT_A_TIME),
            WorkBudgets.Exception("ArtistYearAndRating", Interaction.UNHEART_ALBUM, Work.COMPOSITIONS, 3, CHOICE_THEN_SAVED_RATING),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_DELETE_ALBUM, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.ASK_TO_UNPIN, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.HEART_ALBUM, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_ALBUM_OPTIONS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_GALLERY, 6, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_RATING_SHEET, 36, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_RELEASE_SHEET, 32, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_TRACK_CREDITS, 36, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_TRACK_MENU, 3, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_GALLERY_THUMBNAIL, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.UNHEART_ALBUM, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.UNPIN_ALBUM_WITHOUT_ASKING, 3, MEASURED),
        )
}
