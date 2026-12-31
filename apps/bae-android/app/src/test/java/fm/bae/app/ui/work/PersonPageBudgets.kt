package fm.bae.app.ui.work

private const val EDITOR_RETURNS_FROM_LINK =
    "the editor runs as it returns from the link screen and again as the head answers with the linked record"
private const val LINKED_TEXT_ARRIVES = "the editor fields show again when the linked record supplies their sources and text"
private const val KEPT_PICTURE_COUNT = "the Kept heading shows the new picture count after the picture read answers"
private const val MERGED_PERSON_HEAD = "the page closes the dialog and runs again when the head shows the merged person"
private const val MERGED_PERSON_SECTIONS = "the page returns from the dialog and its section read answers with the merged sections"
private const val PERSON_SAVED = "shows the head as the editor closes, and again once the saved head answers"
private const val VIEWER_KNOWS_WHETHER_KEPT =
    "the viewer's button shows as the picture opens, and runs again once the read of whether the library keeps it answers"
private const val FIELD_SHOWS_TEXT = "the field shows as the editor opens, and again once its text answers"
private const val LINKED_RECORD_ARRIVES = "shows the record the link adds once the person's head answers with it"
private const val CHECK_MOVES = "the check moves from one name to the other: both run, and one lays out anew"
private const val SWIPE_FRAMES = "the swipe scrolls over several frames, and each of them lays out"
private const val OPENS_THEN_LIST_READS =
    "the screen opens, its list lays out again as the count it lays out by opens its reads, and the field takes the focus"
private const val EACH_PICTURE_A_FRAME =
    "the lightbox opens and shows the pictures core lists, and the shown picture and each thumbnail lay out as they decode"
private const val PRESS_THEN_DIALOG =
    "the pressed row is measured as Compose adds its press ripple, and the dialog lays out in the next frame"
private const val LACKED_PAGE_ANSWERS =
    "the page of what the library lacks opens, its read's answer draws it, and the bar takes the answer's title"

/**
 * The work budgets of a person's page, its editor, its pictures and the merge, and of the
 * person's menu in the library's header: each interaction's measured counts.
 */
internal object PersonPageBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AddDeviceBody", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AndroidButton", Interaction.ADD_OTHER_NAME, Work.COMPOSITIONS, 2, ADDED_NAME_BUTTONS),
            WorkBudgets.Exception("AndroidTextField", Interaction.ADD_OTHER_NAME, Work.COMPOSITIONS, 2, ADDED_NAME_FIELDS),
            WorkBudgets.Exception("SectionCount", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, KEPT_PICTURE_COUNT),
            WorkBudgets.Exception("AndroidRadio", Interaction.CHOOSE_MERGE_NAME, Work.COMPOSITIONS, 2, CHECK_MOVES),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.CLOSE_MERGE, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_MERGE, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, MERGED_PERSON_SECTIONS),
            WorkBudgets.Exception("PersonPageOf", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, MERGED_PERSON_HEAD),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, MERGED_PERSON_HEAD),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.CLOSE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidAlbumPage", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception(
                "AndroidPersonPage",
                Interaction.OPEN_BAND_FROM_MEMBER,
                Work.COMPOSITIONS,
                3,
                PERSON_LIST_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("SectionCount", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 3, SECTION_COUNT_ANSWERS),
            WorkBudgets.Exception(
                "AndroidPersonPage",
                Interaction.OPEN_MEMBER_FROM_BAND,
                Work.COMPOSITIONS,
                2,
                PERSON_LIST_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception(
                "AndroidAlbumPage",
                LackedPageInteraction.OPEN_ALBUM_FROM_LACKED_ALBUM,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_PAGE_ANSWERS,
            ),
            WorkBudgets.Exception(
                "AlbumPageBody",
                LackedPageInteraction.OPEN_ALBUM_FROM_LACKED_ALBUM,
                Work.COMPOSITIONS,
                2,
                RUNS_AS_PAGE_ANSWERS,
            ),
            WorkBudgets.Exception(
                "AndroidPersonPage",
                LackedPageInteraction.OPEN_WRITER_FROM_LACKED_WORK,
                Work.COMPOSITIONS,
                2,
                PERSON_LIST_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception(
                "PersonPageOf",
                LackedPageInteraction.OPEN_WRITER_FROM_LACKED_WORK,
                Work.COMPOSITIONS,
                2,
                PERSON_PAGE_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception(
                "AndroidLibraryPerson",
                LackedPageInteraction.OPEN_WRITER_FROM_LACKED_WORK,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
            WorkBudgets.Exception(
                "AndroidPersonPage",
                LackedPageInteraction.OPEN_PERSON_FROM_LACKED_ALBUM,
                Work.COMPOSITIONS,
                2,
                PERSON_LIST_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception(
                "PersonPageOf",
                LackedPageInteraction.OPEN_PERSON_FROM_LACKED_ALBUM,
                Work.COMPOSITIONS,
                2,
                PERSON_PAGE_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception(
                "AndroidLibraryPerson",
                LackedPageInteraction.OPEN_PERSON_FROM_LACKED_ALBUM,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
            WorkBudgets.Exception("BioField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("LinksField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("NameField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception(
                "GalleryThumbnail",
                PersonLightboxInteraction.OPEN_PERSON_LIGHTBOX,
                Work.COMPOSITIONS,
                6,
                THUMBNAIL_RUNS_AS_PICTURE_DECODES,
            ),
            WorkBudgets.Exception("SectionCount", Interaction.OPEN_PERSON_PICTURES, Work.COMPOSITIONS, 2, SECTION_COUNT_ANSWERS),
            WorkBudgets.Exception("AndroidButton", Interaction.OPEN_SOURCE_PICTURE, Work.COMPOSITIONS, 2, VIEWER_KNOWS_WHETHER_KEPT),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.PICK_MERGE_PERSON, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.PICK_MERGE_PERSON, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidSourceField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 5, LINKED_TEXT_ARRIVES),
            WorkBudgets.Exception("BioField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, LINKED_TEXT_ARRIVES),
            WorkBudgets.Exception("LinksField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, LINKED_TEXT_ARRIVES),
            WorkBudgets.Exception("NameField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, LINKED_TEXT_ARRIVES),
            WorkBudgets.Exception("SourceButton", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 5, LINKED_TEXT_ARRIVES),
            WorkBudgets.Exception("AndroidLinkedRecords", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, LINKED_RECORD_ARRIVES),
            WorkBudgets.Exception("AndroidEditForm", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, EDITOR_RETURNS_FROM_LINK),
            WorkBudgets.Exception("AndroidLibraryPersonEdit", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, EDITOR_RETURNS_FROM_LINK),
            WorkBudgets.Exception(
                "AndroidLibraryPersonEditContainer",
                Interaction.PICK_PERSON_LINK,
                Work.COMPOSITIONS,
                2,
                EDITOR_RETURNS_FROM_LINK,
            ),
            WorkBudgets.Exception("PersonHeader", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_SAVED),
            WorkBudgets.Exception("AndroidPersonPage", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 3, PERSON_PAGE_SAVED),
            WorkBudgets.Exception("PersonPageOf", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 3, PERSON_PAGE_SAVED),
            WorkBudgets.Exception("AndroidLibraryPerson", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_SAVED),
            WorkBudgets.Exception(
                "AndroidDiscogsDataNotice",
                PersonNoticeInteraction.OPEN_SOURCE_MENU_DISCOGS_NOTICE,
                Work.INTRINSICS,
                3,
                MENU_WINDOW_MEASURES_AT_PRESS,
            ),
            WorkBudgets.Exception(
                "AndroidMenuEntry",
                PersonNoticeInteraction.OPEN_SOURCE_MENU_DISCOGS_NOTICE,
                Work.INTRINSICS,
                9,
                MENU_WINDOW_MEASURES_AT_PRESS,
            ),
            WorkBudgets.Exception(
                "GivesRow",
                PersonNoticeInteraction.OPEN_SOURCE_MENU_DISCOGS_NOTICE,
                Work.INTRINSICS,
                9,
                MENU_WINDOW_MEASURES_AT_PRESS,
            ),
            WorkBudgets.Exception(
                "SourceRow",
                PersonNoticeInteraction.OPEN_SOURCE_MENU_DISCOGS_NOTICE,
                Work.INTRINSICS,
                9,
                MENU_WINDOW_MEASURES_AT_PRESS,
            ),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_OPEN_LINK, 2, PRESS_THEN_DIALOG),
            WorkBudgets.FrameException(Interaction.CHOOSE_MERGE_NAME, 2, MEASURED),
            WorkBudgets.FrameException(LackedPageInteraction.OPEN_LACKED_ALBUM, 3, LACKED_PAGE_ANSWERS),
            WorkBudgets.FrameException(LackedPageInteraction.OPEN_LACKED_PART, 3, LACKED_PAGE_ANSWERS),
            WorkBudgets.FrameException(LackedPageInteraction.OPEN_LACKED_WORK, 3, LACKED_PAGE_ANSWERS),
            WorkBudgets.FrameException(Interaction.OPEN_LINKED_RECORD_WITH_NO_APP, 2, NOTICE_UNDER_LINK),
            WorkBudgets.FrameException(Interaction.OPEN_MERGE, 5, OPENS_THEN_LIST_READS),
            WorkBudgets.FrameException(PersonLightboxInteraction.OPEN_PERSON_LIGHTBOX, 8, EACH_PICTURE_A_FRAME),
            WorkBudgets.FrameException(PersonLightboxInteraction.SWIPE_PERSON_LIGHTBOX, 16, SWIPE_FRAMES),
            WorkBudgets.FrameException(Interaction.OPEN_PERSON_MENU, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_SITE_LINK_WITH_NO_APP, 2, NOTICE_UNDER_LINK),
            WorkBudgets.FrameException(Interaction.OPEN_PERSON_OPTIONS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_MERGE_PERSON, 7, EACH_ANSWER_A_FRAME),
            WorkBudgets.FrameException(Interaction.PICK_SOURCE_BIO, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_SOURCE_LINKS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_SOURCE_NAME, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.SCROLL_PERSON, 7, SWIPE_FRAMES),
        )
}
