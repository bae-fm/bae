package fm.bae.app.ui.work

/**
 * The work budgets of the interactions on an album's page: each interaction's measured counts, with why each is over
 * the default. A count that differs from run to run, as playback's do, is the highest seen.
 */
internal object AlbumDetailBudgets {
    private const val BOTH_ROW_FORMS_VARY =
        "both forms of the row run as its menu closes and as its mark changes, once for each playback state that " +
            "takes a frame of its own"
    private const val CHOICE_THEN_SAVED_RATING =
        "the heart shows the person's choice at once and runs again as the saved rating answers with who hearts " +
            "the album, and once between them when the write returns before that answer"
    private const val UNPIN_THEN_STORAGE =
        "the menu drops Unpin as the unpin starts, and offers Pin as the storage answers"
    private const val RING_MOVES = "the thumbnail that gains the ring and the one that loses it each run"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("ArtistYearAndRating", Interaction.HEART_ALBUM, Work.COMPOSITIONS, 3, CHOICE_THEN_SAVED_RATING),
            WorkBudgets.Exception("GalleryThumbnail", Interaction.OPEN_GALLERY, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("AndroidSheet", Interaction.OPEN_TRACK_CREDITS, Work.COMPOSITIONS, 3, CREDITS_SHEET_TWO_FORMS),
            WorkBudgets.Exception("AndroidSheetBody", Interaction.OPEN_TRACK_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("TrackCreditsSheet", Interaction.OPEN_TRACK_CREDITS, Work.COMPOSITIONS, 2, RUNS_AS_CREDITS_ANSWER),
            WorkBudgets.Exception("GalleryThumbnail", Interaction.PICK_GALLERY_THUMBNAIL, Work.COMPOSITIONS, 2, RING_MOVES),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.PICK_RELEASE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.PICK_RELEASE, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("AlbumTrackRow", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 10, TWO_FORMS),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackLead", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 4, BOTH_ROW_FORMS_VARY),
            WorkBudgets.Exception("AndroidTransport", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("NowPlayingTransportButtons", Interaction.PLAY_ALBUM, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("AlbumTrackRow", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidIconButton", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 10, TWO_FORMS),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception(
                "AndroidSeekBarContainer",
                Interaction.PLAY_TRACK_FROM_MENU,
                Work.COMPOSITIONS,
                3,
                VARIES_WITH_THE_FRAMES,
            ),
            WorkBudgets.Exception("AndroidTrackLead", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 6, BOTH_ROW_FORMS_VARY),
            WorkBudgets.Exception("AndroidTransport", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 3, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("NowPlayingTransportButtons", Interaction.PLAY_TRACK_FROM_MENU, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumBarActions", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumDetailPage", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumLoaded", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 4, MEASURED),
            WorkBudgets.Exception("AndroidAlbumDetailContent", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("Byline", Interaction.SET_PRIMARY_RELEASE, Work.COMPOSITIONS, 3, MEASURED),
            WorkBudgets.Exception("AlbumTrackRow", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidIconButton", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 10, TWO_FORMS),
            WorkBudgets.Exception("AndroidPlayPause", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBar", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidSeekBarContainer", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackLead", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("AndroidTrackRow", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 4, BOTH_ROW_FORMS_VARY),
            WorkBudgets.Exception("AndroidTransport", Interaction.SHUFFLE_ALBUM, Work.COMPOSITIONS, 2, VARIES_WITH_THE_FRAMES),
            WorkBudgets.Exception("ArtistYearAndRating", Interaction.UNHEART_ALBUM, Work.COMPOSITIONS, 3, CHOICE_THEN_SAVED_RATING),
            WorkBudgets.Exception("AlbumBarActions", Interaction.UNPIN_ALBUM_WITHOUT_ASKING, Work.COMPOSITIONS, 2, UNPIN_THEN_STORAGE),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.UNPIN_ALBUM_WITHOUT_ASKING, Work.COMPOSITIONS, 2, UNPIN_THEN_STORAGE),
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
            WorkBudgets.FrameException(Interaction.PLAY_ALBUM, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_ALBUM_NEXT, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_TRACK_FROM_MENU, 9, MEASURED),
            WorkBudgets.FrameException(Interaction.PLAY_TRACK_NEXT, 4, MEASURED),
            WorkBudgets.FrameException(Interaction.SHUFFLE_ALBUM, 6, MEASURED),
            WorkBudgets.FrameException(Interaction.UNHEART_ALBUM, 5, MEASURED),
            WorkBudgets.FrameException(Interaction.UNPIN_ALBUM_WITHOUT_ASKING, 3, MEASURED),
        )
}
