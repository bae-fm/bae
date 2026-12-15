package fm.bae.app.ui.work

private const val PERSON_KEEPS_PICTURE = "the screen reads the person's head, which core answers again as the person keeps a picture"
private const val EDITOR_RETURNS_FROM_LINK =
    "the editor runs as it returns from the link screen and again as the head answers with the linked record"
private const val PERSON_SAVED = "shows the head as the editor closes, and again once the saved head answers"
private const val VIEWER_KNOWS_WHETHER_KEPT =
    "the viewer's button shows as the picture opens, and runs again once the read of whether the library keeps it answers"
private const val FIELD_SHOWS_TEXT = "the field shows as the editor opens, and again once its text answers"
private const val LINKED_RECORD_ARRIVES = "shows the record the link adds once the person's head answers with it"
private const val CHECK_MOVES = "the check moves from one name to the other: both run, and one lays out anew"
private const val PICTURES_ANSWER_TWICE = "core answers the pictures read twice as it keeps a picture, and each answer shows"
private const val PICTURES_LOAD =
    "a tile's slot runs again as its picture loads; the count when each picture loads in a frame of its own"
private const val SWIPE_FRAMES = "the swipe scrolls over several frames, and each of them lays out"
private const val OPENS_THEN_READS_ANSWER = "the screen or dialog opens, and each of its reads answers in a later frame"
private const val MENU_THEN_SOURCES = "the menu opens with a spinner, and lays out again once the sources answer"
private const val PRESS_THEN_DIALOG =
    "the pressed row is measured as Compose adds its press ripple, and the dialog lays out in the next frame"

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
            WorkBudgets.Exception("ImageSlot", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, PICTURES_ANSWER_TWICE),
            WorkBudgets.Exception("PersonScreen", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, PERSON_KEEPS_PICTURE),
            WorkBudgets.Exception("SectionCount", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, SECTION_COUNT_ANSWERS),
            WorkBudgets.Exception("SlotContent", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 3, PICTURE_ARRIVES),
            WorkBudgets.Exception("PictureTile", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, PICTURES_ANSWER_TWICE),
            WorkBudgets.Exception("AndroidRadio", Interaction.CHOOSE_MERGE_NAME, Work.COMPOSITIONS, 2, CHECK_MOVES),
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_MERGE, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_MERGE, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonScreen", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonScreen", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("ImageSlot", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, PICTURE_ARRIVES),
            WorkBudgets.Exception("PersonScreen", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, PERSON_KEEPS_PICTURE),
            WorkBudgets.Exception("PictureTile", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 3, PICTURES_ANSWER_TWICE),
            WorkBudgets.Exception("SectionCount", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 3, SECTION_COUNT_ANSWERS),
            WorkBudgets.Exception("SlotContent", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 3, PICTURES_LOAD),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception(
                "PersonPageContent",
                Interaction.OPEN_BAND_FROM_MEMBER,
                Work.COMPOSITIONS,
                3,
                PERSON_LIST_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 3, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("SectionCount", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 3, SECTION_COUNT_ANSWERS),
            WorkBudgets.Exception(
                "PersonPageContent",
                Interaction.OPEN_MEMBER_FROM_BAND,
                Work.COMPOSITIONS,
                2,
                PERSON_LIST_SECTIONS_ANSWER,
            ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("BioField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("LinksField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("NameField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("SectionCount", Interaction.OPEN_PERSON_PICTURES, Work.COMPOSITIONS, 2, SECTION_COUNT_ANSWERS),
            WorkBudgets.Exception("AndroidButton", Interaction.OPEN_SOURCE_PICTURE, Work.COMPOSITIONS, 2, VIEWER_KNOWS_WHETHER_KEPT),
            WorkBudgets.Exception("PersonPageContent", Interaction.PICK_MERGE_PERSON, Work.COMPOSITIONS, 2, PERSON_LIST_SECTIONS_ANSWER),
            WorkBudgets.Exception("PersonPageOf", Interaction.PICK_MERGE_PERSON, Work.COMPOSITIONS, 2, PERSON_PAGE_SECTIONS_ANSWER),
            WorkBudgets.Exception("AndroidSourceField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 5, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("BioField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("LinkedRecords", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, LINKED_RECORD_ARRIVES),
            WorkBudgets.Exception("LinksField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("NameField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("PersonEditBody", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, EDITOR_RETURNS_FROM_LINK),
            WorkBudgets.Exception("PersonEditPage", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, EDITOR_RETURNS_FROM_LINK),
            WorkBudgets.Exception("PersonEditScreen", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, EDITOR_RETURNS_FROM_LINK),
            WorkBudgets.Exception("SourceButton", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 4, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("PersonHeader", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_SAVED),
            WorkBudgets.Exception("PersonPageContent", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 3, PERSON_PAGE_SAVED),
            WorkBudgets.Exception("PersonPageOf", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 3, PERSON_PAGE_SAVED),
            WorkBudgets.Exception("PersonScreen", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_SAVED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_OPEN_LINK, 2, PRESS_THEN_DIALOG),
            WorkBudgets.FrameException(Interaction.CHOOSE_MERGE_NAME, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_BIO_MENU, 3, MENU_THEN_SOURCES),
            WorkBudgets.FrameException(Interaction.OPEN_LINKS_MENU, 3, MENU_THEN_SOURCES),
            WorkBudgets.FrameException(Interaction.OPEN_MERGE, 4, OPENS_THEN_READS_ANSWER),
            WorkBudgets.FrameException(Interaction.OPEN_NAME_MENU, 3, MENU_THEN_SOURCES),
            WorkBudgets.FrameException(Interaction.OPEN_PERSON_MENU, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.OPEN_PERSON_OPTIONS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_MERGE_PERSON, 7, EACH_ANSWER_A_FRAME),
            WorkBudgets.FrameException(Interaction.PICK_SOURCE_BIO, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_SOURCE_LINKS, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.PICK_SOURCE_NAME, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.SCROLL_PERSON, 9, SWIPE_FRAMES),
        )
}
