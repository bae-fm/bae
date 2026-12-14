package fm.bae.app.ui.work

/** Why a composable that emits no node in an interaction may run as often as its table says. */
internal const val EMITS_NO_NODE = "emits no node that laid out in this interaction; the count measured as it ran"

/** Why a count is over the default when no reason for it is known. */
internal const val MEASURED = "the count measured as the interaction ran; no reason for work over the default is known"

/** Why a composable that returns something to its caller may run as often as its table says. */
internal const val VALUE_OR_MODIFIER = "returns a value or a modifier and emits no node; it runs with each run of its caller"

/** Why a composable with no root node of its own that counts layout may run as often as its table says. */
internal const val INSIDE_CALLER = "has no root node that counts layout in this interaction; no reason for work over the default is known"

/** Why a person's page may run more often than the default. */
internal const val RUNS_FOR_EACH_PERSON_READ =
    "the page shows its head, its sections and its text, each from a read of its own, so it runs again for each answer"

/** Why a page that reads several answers itself may run more often than the default. */
internal const val RUNS_FOR_EACH_ANSWER = "the page reads the answers of its reads itself, so it runs again for each answer"

/** Why a composable with two forms of one name may run for both. */
internal const val TWO_FORMS = "the composable has two forms under one name, one calling the other, and both count"

/** Why what shows playback may run once for each state. */
internal const val VARIES_WITH_THE_FRAMES =
    "playback sends its loading and playing states on its own time; the count when each state takes a frame of its own"

/** Why a list's rows may run again as their order changes. */
internal const val NEW_ROW_VALUES = "each row of the new order arrives as a new value, and both forms of the row run for it"

/** Why the grid's cards may run again as their order changes. */
internal const val ANOTHER_ALBUM_AT_EACH_PLACE = "the new order puts another album in each card's place"

/** Why more cards may compose than the grid shows. */
internal const val CARD_FOR_EACH_SQUARE =
    "the count answers before the rows, so the grid composes a card for each square it showed first, " +
        "and fewer cards than squares fit the screen"

/** Why a menu may run twice in one interaction. */
internal const val MENU_OPENS_AND_CLOSES = "the menu opens and then closes, and runs once for each"

/** Why the library's heading may run twice as it switches views. */
internal const val MENU_CLOSES_ON_NEW_VIEW = "the heading runs as its menu opens and again as the view it names changes"

/** Why a menu's items may run again after a choice. */
internal const val ITEM_SHOWS_CHOICE =
    "each item runs as the menu opens, and an item that the choice changes runs again while the menu closes"

/** Why menus may run three times as a track's menu opens its album. */
internal const val TRACK_MENU_AND_PAGE_MENU =
    "the track's menu closes, and the album page's menu runs with the page and again as the storage answers"

/** Why a screen may run again for its read's answer. */
internal const val OPENS_READ_THEN_ANSWER = "the screen runs as it opens its read and again for the read's answer"

/** Why a pull's retry may run twice. */
internal const val RETRY_STARTS_AND_ENDS = "the retry's spinner and status line show as it starts and go as it ends"

/** Why the screens around the library may run twice for a shortcut. */
internal const val TAKES_SHORTCUT_THEN_RETURNS =
    "runs as the shortcut's request arrives and again as the screen returns to the library"

/** Why what shows a release's storage may run again. */
internal const val RUNS_AS_STORAGE_ANSWERS = "shows what the release's storage read answers, which arrives after the page"

/** Why what shows a release's details may run again. */
internal const val RUNS_AS_DETAILS_ANSWER = "shows what the release's details read answers, which arrives after the page"

/** Why a page's section headings may run again. */
internal const val LIST_BUILT_FOR_EACH_ANSWER = "the page builds its list again for each answer, and the section headings with it"

/** Why the window may lay out in more frames as the heading shrinks. */
internal const val HEADING_SHRINKS = "the heading shrinks into the slim bar over 150 ms as the grid scrolls"

/** Why menus may run twice as History opens. */
internal const val PERSON_MENU_AND_WHOSE_MENU =
    "the person's menu closes, and History's menu of whose plays composes once the list's count answers"

/** Why the Playlists list may run again after it opens. */
internal const val CAN_CREATE_ANSWERS =
    "New playlist shows once the read of whether the person can make one answers, after the screen opens"

/** Why the album page may run again after it opens. */
internal const val RUNS_AS_PAGE_ANSWERS = "runs as the page opens and again as its four reads have answered"

/** Why the album page's menu may run again. */
internal const val RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE =
    "shows the page's menu as the page answers, and runs again as the release's storage answers"

/** Why the Credits sheet's outer form may run again. */
internal const val CREDITS_SHEET_TWO_FORMS =
    "the sheet has two forms under one name, and the outer one runs again as the credits answer with the " +
        "track's number"

/** Why what the Credits sheet holds may run again. */
internal const val RUNS_AS_CREDITS_ANSWER =
    "the sheet opens with a spinner and runs again as the credits answer with the track's number"

/** Why the bar's title may run again as a page opens at a track. */
internal const val TITLE_SHOWS_ONCE_HEADER_LEAVES =
    "shows nothing as the page opens, and its picture and name once the page has scrolled to the track"

/** Why the menus of the album page's rows may run as a track's menu closes. */
internal const val CLOSED_PAGE_MENUS_RUN_WITH_PAGE =
    "the album page's menu and its tracks' closed menus run with the page, and only one menu lays out"

/** Why a list may be placed once more than the frames it scrolls in. */
internal const val PLACED_TWICE_AS_SWIPE_STARTS = "the list is placed once in each frame of the swipe, and twice in the first"

/** Why a scroll may lay out in more frames. */
internal const val FLING_FRAMES = "the swipe scrolls over several frames, and each of them lays out what moves"

/** Why a page's reads may each lay out in a frame. */
internal const val EACH_ANSWER_A_FRAME = "each of the page's reads answers on its own, and each answer lays out in a frame"

/** Why the library may lay out in more frames as a page closes over it. */
internal const val LIBRARY_THEN_ROWS = "the library returns with its heading first, and its list and rows in later frames"

/** Why opening a page may lay out in more frames. */
internal const val PRESS_THEN_PAGE_ANSWERS =
    "the pressed row lays out, then the new page, and then what each later answer of its reads shows"

/** Why playing from a menu may lay out in more frames. */
internal const val MENU_THEN_PLAYBACK_STATES =
    "the menu closes, and the now-playing bar lays out as each of playback's states arrives"

/** Why adding to the queue from a menu may lay out in more frames. */
internal const val MENU_THEN_SNACKBAR = "the menu closes over two frames, and then the snackbar shows"

/** Why a sheet may lay out in many frames. */
internal const val SHEET_SLIDES_UP = "the sheet slides up, and each frame of the slide lays it out"

/** Why each row's menu may run in an interaction that opens none. */
internal const val CLOSED_MENUS = "each row has a ⋮ menu, which runs closed and emits no node"

/** Why a removal's screens may work again. */
internal const val REMOVAL_STEPS =
    "core counts what a removal loses and then removes the library in steps, and what shows each step runs again"

/** Why each ⋮ button may run several times during a removal. */
internal const val BUTTONS_FOR_EACH_STEP =
    "each ⋮ button disables and enables again as the removal's steps come, and both forms of the button run each time"

/** Why the details sheet may run again. */
internal const val STANDING_ANSWERS = "the sheet opens before core says how the library stands, and runs again to show the answer"

/** Why switching libraries may take more frames. */
internal const val SCREENS_OF_A_SWITCH = "the window shows the closing screen, the opening screen and then the library's page"

/** Why going back may take more frames. */
internal const val PAGE_RETURNS = "the library's page returns and then shows what its reads answer"

/** Why a dialog may run again. */
internal const val DIALOG_STATES =
    "the dialog runs as it opens and again for each state of its change, which enables or disables its buttons"

/** Why a page may run again as it opens. */
internal const val RUNS_AS_EACH_READ_ANSWERS = "the page's reads answer one at a time, and what shows each answer runs again"

/** Why a page may run again as a change runs. */
internal const val RUNS_FOR_EACH_STATE =
    "the change has states and changes several reads, which arrive one at a time, and what shows each runs again"

/** Why a rating row may run several times for one choice. */
internal const val PICK_THEN_STORED =
    "the row shows the pick, then the stored system again from the write's return until the read answers, then the pick"

/** Why what shows a picture may run again. */
internal const val PICTURE_ARRIVES = "the picture's bytes arrive after the page, and its slot runs again to show them"

/** Why the library's person menu may run twice as a library opens. */
internal const val VARIES_WITH_THE_PERSONS_READ =
    "the person's read answers on its own time; the count when its answer takes a frame of its own"

/** Why opening a dialog from a menu takes more frames. */
internal const val MENU_THEN_DIALOG = "the menu opens over two frames, and then the dialog shows over two"

/** Why picking from a setting's menu takes more frames. */
internal const val MENU_THEN_STORED_CHOICE =
    "the tap lays out the row, the menu opens and closes over several frames, and then the stored choice shows"

/** Why the reset's screen may run again. */
internal const val SPINNER_GIVES_WAY_TO_STEPS =
    "the screen runs as the reset's steps arrive, and again as a counted step starts or ends, which swaps " +
        "its spinner for the step's bar"

/** Why a running restore or join may run again. */
internal const val CANCEL_ARRIVES =
    "runs as the call starts, and again as core says whether it can be cancelled or that it waits for " +
        "approval"

/** Why a progress may run again. */
internal const val PROGRESS_FORMS_AND_STEPS =
    "the progress has two forms under one name, one calling the other, and both count; they run again as " +
        "a counted step starts or ends"

/** Why a call may lay the window out in more frames. */
internal const val SCREENS_OF_A_CALL =
    "the call's screens and the lines core reports follow one another, and each lays out in its own frame"
