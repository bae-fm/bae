package fm.bae.app.ui.work

private const val PERSON_SAVED = "shows the head as the editor closes, and again once the saved head answers"
private const val SPINNER_THEN_CODE = "the dialog shows its spinner, and runs again once core answers with the code"
private const val ADDED_NAME_AND_ITS_FIELD =
    "the added name's row and the field that adds one both run, and one of them lays out anew"
private const val VIEWER_KNOWS_WHETHER_KEPT =
    "the viewer's button shows as the picture opens, and runs again once the read of whether the library keeps it answers"
private const val PICKS_LANGUAGE_THEN_ANSWER =
    "runs as the person picks a language and as its text answers, and nothing of it lays out anew"
private const val FIELD_SHOWS_TEXT = "the field shows as the editor opens, and again once its text answers"
private const val LINKED_RECORD_ARRIVES = "shows the record the link adds once the person's head answers with it"
private const val CHECK_MOVES = "the check moves from one name to the other: both run, and one lays out anew"
private const val PICTURES_ANSWER_TWICE = "core answers the pictures read twice as it keeps a picture, and each answer shows"
private const val TILE_FORMS_AND_ANSWERS =
    "the tile has two forms under one name, and core answers the pictures read twice as it keeps a picture"
private const val PICTURES_LOAD =
    "a tile's slot runs again as its picture loads; the count when each picture loads in a frame of its own"
private const val SEARCH_THEN_MATCHES =
    "the screen runs for a typed name, as its search starts and for the matches; the count when each takes a frame"
private const val SWIPE_FRAMES = "the swipe scrolls over several frames, and each of them lays out"
private const val OPENS_THEN_READS_ANSWER = "the screen or dialog opens, and each of its reads answers in a later frame"
private const val MENU_THEN_SOURCES = "the menu opens with a spinner, and lays out again once the sources answer"
private const val PICTURES_LOAD_IN_FRAMES =
    "the pictures load off the main thread; the count when each that arrives takes a frame of its own"

/**
 * The work budgets of a person's page, its editor, its pictures and the merge, and of the
 * person's menu in the library's header: each interaction's measured counts.
 */
internal object PersonPageBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AddDeviceBody", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AddDeviceDialog", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AddDeviceDialogContent", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AndroidDialog", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AndroidDialogActions", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AndroidDialogContent", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("DialogActionButton", Interaction.ADD_DEVICE_FROM_MENU, Work.COMPOSITIONS, 2, SPINNER_THEN_CODE),
            WorkBudgets.Exception("AndroidButton", Interaction.ADD_OTHER_NAME, Work.COMPOSITIONS, 2, ADDED_NAME_AND_ITS_FIELD),
            WorkBudgets.Exception("AndroidTextField", Interaction.ADD_OTHER_NAME, Work.COMPOSITIONS, 2, ADDED_NAME_AND_ITS_FIELD),
            WorkBudgets.Exception("ActivityDismissalsPruned", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("ImageSlot", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, PICTURES_ANSWER_TWICE),
            WorkBudgets.Exception("PersonPicturesPage", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, PICTURES_ANSWER_TWICE),
            WorkBudgets.Exception("PersonPicturesScreen", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonScreen", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PictureTile", Interaction.ADD_PERSON_PICTURE, Work.COMPOSITIONS, 4, TILE_FORMS_AND_ANSWERS),
            WorkBudgets.Exception("AndroidRadio", Interaction.CHOOSE_MERGE_NAME, Work.COMPOSITIONS, 2, CHECK_MOVES),
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_MERGE, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_MERGE, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_PERSON_EDIT, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_PERSON_EDIT, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageContent", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.CLOSE_SECTION, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidSearchSection", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonPageContent", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.CONFIRM_MERGE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("ActivityDismissalsPruned", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonPicturesPage", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, PICTURES_ANSWER_TWICE),
            WorkBudgets.Exception("PersonPicturesScreen", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonScreen", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PictureTile", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 5, TILE_FORMS_AND_ANSWERS),
            WorkBudgets.Exception("SlotContent", Interaction.KEEP_SOURCE_PICTURE, Work.COMPOSITIONS, 4, PICTURES_LOAD),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_ALBUM_FROM_PERSON, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("AlbumBarActions", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumDetailScreen", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("AlbumOptionsMenu", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS),
            WorkBudgets.Exception("AlbumPageBody", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("ReleaseDetailsBlock", Interaction.OPEN_ALBUM_FROM_SECTION, Work.COMPOSITIONS, 2, RUNS_AS_DETAILS_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_ARTIST, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_BAND_FROM_MEMBER, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonPageContent", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.OPEN_MEMBER_FROM_BAND, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("BioField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("LinksField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("NameField", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("PersonEditBody", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("PersonEditPage", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("PersonEditScreen", Interaction.OPEN_PERSON_EDIT, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("PersonLinkPage", Interaction.OPEN_PERSON_LINK, Work.COMPOSITIONS, 2, SEARCH_THEN_MATCHES),
            WorkBudgets.Exception("PersonLinkScreen", Interaction.OPEN_PERSON_LINK, Work.COMPOSITIONS, 2, SEARCH_THEN_MATCHES),
            WorkBudgets.Exception("AndroidSearchSection", Interaction.OPEN_PERSON_PICTURES, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("PersonPicturesPage", Interaction.OPEN_PERSON_PICTURES, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("AndroidButton", Interaction.OPEN_SOURCE_PICTURE, Work.COMPOSITIONS, 2, VIEWER_KNOWS_WHETHER_KEPT),
            WorkBudgets.Exception("WorkDetailScreen", Interaction.OPEN_WORK_FROM_PERSON, Work.COMPOSITIONS, 2, OPENS_READ_THEN_ANSWER),
            WorkBudgets.Exception("PersonPageContent", Interaction.PICK_MERGE_PERSON, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.PICK_MERGE_PERSON, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("AndroidSourceField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 5, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("BioField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("LinkedRecords", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, LINKED_RECORD_ARRIVES),
            WorkBudgets.Exception("LinksField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 2, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("NameField", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 3, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("PersonEditBody", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("PersonEditPage", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("PersonEditScreen", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 3, RUNS_FOR_EACH_ANSWER),
            WorkBudgets.Exception("SourceButton", Interaction.PICK_PERSON_LINK, Work.COMPOSITIONS, 4, FIELD_SHOWS_TEXT),
            WorkBudgets.Exception("PersonPicturesScreen", Interaction.REMOVE_PERSON_PICTURE, Work.COMPOSITIONS, 2, MEASURED),
            WorkBudgets.Exception("PersonHeader", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_SAVED),
            WorkBudgets.Exception("PersonPageContent", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonPageOf", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 4, RUNS_FOR_EACH_PERSON_READ),
            WorkBudgets.Exception("PersonScreen", Interaction.SAVE_PERSON_EDIT, Work.COMPOSITIONS, 2, PERSON_SAVED),
            WorkBudgets.Exception("AndroidLibraryRow", Interaction.SEARCH_PERSON_LINK, Work.COMPOSITIONS, 2, TWO_FORMS),
            WorkBudgets.Exception("PersonLinkPage", Interaction.SEARCH_PERSON_LINK, Work.COMPOSITIONS, 3, SEARCH_THEN_MATCHES),
            WorkBudgets.Exception("PersonLinkScreen", Interaction.SEARCH_PERSON_LINK, Work.COMPOSITIONS, 3, SEARCH_THEN_MATCHES),
            WorkBudgets.Exception("PersonEditScreen", Interaction.SWITCH_EDIT_LANGUAGE, Work.COMPOSITIONS, 2, PICKS_LANGUAGE_THEN_ANSWER),
            WorkBudgets.Exception("PersonPicturesScreen", Interaction.USE_PICTURE_AS_MAIN, Work.COMPOSITIONS, 2, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.CHOOSE_MERGE_NAME, 2, MEASURED),
            WorkBudgets.FrameException(Interaction.KEEP_SOURCE_PICTURE, 3, PICTURES_LOAD_IN_FRAMES),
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
