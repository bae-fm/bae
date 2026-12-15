package fm.bae.app.ui.work

/** Why a count is over the default when no reason for it is known. */
internal const val MEASURED = "the count measured as the interaction ran; no reason for work over the default is known"

/** Why a person's page may run more often than the default. */
internal const val PERSON_PAGE_SECTIONS_ANSWER =
    "the page opens the read of each section as the sections answer, so it runs as it opens its reads and again for them"

/** Why a person's list may run more often than the default. */
internal const val PERSON_LIST_SECTIONS_ANSWER = "the list takes the page's sections, and runs again as they answer"

/** Why a person's page and its list run for a saved head. */
internal const val PERSON_PAGE_SAVED =
    "the page returns from the editor, runs as its sections answer and again as the saved head answers"

/** Why the grid's cards may run again as their order changes. */
internal const val ANOTHER_ALBUM_AT_EACH_PLACE = "the new order puts another album in each card's place"

/** Why more cards may compose than the grid shows. */
internal const val CARD_FOR_EACH_SQUARE =
    "the count answers before the rows, so the grid composes a card for each square it showed first, " +
        "and fewer cards than squares fit the screen"

/** Why a menu may run twice in one interaction. */
internal const val MENU_OPENS_AND_CLOSES = "the menu opens and then closes, and runs once for each"

/** Why a menu's items may run again after a choice. */
internal const val ITEM_SHOWS_CHOICE =
    "each item runs as the menu opens, and an item that the choice changes runs again while the menu closes"

/** Why a screen may run again for its read's answer. */
internal const val OPENS_READ_THEN_ANSWER = "the screen runs as it opens its read and again for the read's answer"

/** Why a pull's retry may run twice. */
internal const val RETRY_STARTS_AND_ENDS = "the retry's spinner and status line show as it starts and go as it ends"

/** Why the screens around the library may run twice for a shortcut. */
internal const val TAKES_SHORTCUT_THEN_RETURNS =
    "runs as the shortcut's request arrives and again as the screen returns to the library"

/** Why what shows a release's details may run again. */
internal const val RUNS_AS_DETAILS_ANSWER = "shows what the release's details read answers, which arrives after the page"

/** Why the window may lay out in more frames as the heading shrinks. */
internal const val HEADING_SHRINKS = "the heading shrinks into the slim bar over 150 ms as the grid scrolls"

/** Why menus may run twice as History opens. */
internal const val PERSON_MENU_AND_WHOSE_MENU =
    "the person's menu runs as it opens, and History's menu of whose plays composes once the list's count answers"

/** Why menus may run three times as History opens on a play. */
internal const val PERSON_MENU_WHOSE_MENU_AND_ROW_MENU =
    "the person's menu runs as it opens, History's menu of whose plays composes once the list's count " +
        "answers, and the play's row composes its closed menu"

/** Why the Playlists list may run again after it opens. */
internal const val CAN_CREATE_ANSWERS =
    "New playlist shows once the read of whether the person can make one answers, after the screen opens"

/** Why the album page may run again after it opens. */
internal const val RUNS_AS_PAGE_ANSWERS = "runs as the page opens and again as its four reads have answered"

/** Why what the Credits sheet holds may run again. */
internal const val RUNS_AS_CREDITS_ANSWER =
    "the sheet opens with a spinner and runs again as the credits answer with the track's number"

/** Why the album page runs again as the person picks a release. */
internal const val PICK_THEN_PAGE_ANSWERS =
    "runs as the person picks the release and again as the page's reads answer for it"

/** Why the album page's parts run again after a release is made the primary one. */
internal const val PRIMARY_ANSWERS_ONE_AT_A_TIME =
    "the write changes the album's head, its release choices and the shown release, which answer one at a time " +
        "and each make a new page"

/** Why the album header's byline runs again after a release is made the primary one. */
internal const val CHOICES_AND_NAME_ANSWER_ONE_AT_A_TIME =
    "shows the album's release choices and the shown release's name, which answer one at a time after the write"

/** Why a gallery thumbnail runs again as the gallery opens. */
internal const val THUMBNAIL_RUNS_AS_PICTURE_DECODES =
    "each thumbnail runs as the gallery opens and again as its picture decodes, which gives it its shape"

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

/** Why adding to the queue from a menu may lay out in more frames. */
internal const val MENU_THEN_SNACKBAR =
    "the menu closes over two frames, the page's content lays out once, and the snackbar lays out twice"

/** Why a sheet may lay out in many frames. */
internal const val SHEET_SLIDES_UP = "the sheet slides up, and each frame of the slide lays it out"

/** Why each row's menu may run in an interaction that opens none. */
internal const val CLOSED_MENUS = "each row has a ⋮ menu, which runs closed and emits no node"

/** Why menus may run twice as a row's menu asks to remove a library. */
internal const val ROW_MENU_AND_MENU_AS_QUESTION_SHOWS =
    "the row's ⋮ menu runs as it opens, and a ⋮ menu composes closed as the removal's question shows"

/** Why menus may run three times as a track leaves the queue. */
internal const val ROW_MENU_AND_QUEUE_ROW_MENU =
    "the track's menu opens and closes, and a queue row composes its closed menu as the queue answers"

/** Why a removal's screens may work again. */
internal const val REMOVAL_STEPS =
    "core counts what a removal loses and then removes the library in steps, and what shows each step runs again"

/** Why the add-device dialog's body may run again. */
internal const val SPINNER_THEN_CODE = "the body shows its spinner, and runs again once core answers with the code"

/** Why what shows an invite may run again. */
internal const val INVITE_SHOWS_CODE =
    "the invite's code replaces the bar that says it is being shared, and what shows the invite runs again"

/** Why a composable that shows a dialog while its state is set may run again. */
internal const val SHOWS_DIALOG_WHILE_SET =
    "the composable shows its dialog while its state is set, so it runs as the state is set and again as it ends"

/** Why the role toggle may run again. */
internal const val ROLE_TOGGLE_CHANGES =
    "the toggle shows the label and the enabled state of the role change the library offers, which change with " +
        "the change's states"

/** Why the You card may run again. */
internal const val YOU_CARD_SHOWS_PICTURE =
    "the card reads the person, whose picture version changes when the picture is set, and passes it to the picture rows"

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

/** Why opening a dialog from a menu takes more frames. */
internal const val MENU_THEN_DIALOG = "the menu opens over two frames, and then the dialog shows over two"

/** Why picking from a setting's menu takes more frames. */
internal const val MENU_THEN_STORED_CHOICE =
    "the tap lays out the row, the menu opens and closes over several frames, and then the stored choice shows"

/** Why the part that shows a spinner or a step's bar may run again. */
internal const val SPINNER_GIVES_WAY_TO_STEPS =
    "a counted step starting or ending swaps the spinner for the step's bar, and each swap runs the part that decides"

/** Why Back's cancel may run again. */
internal const val BACK_CANCELS_WHILE_ALLOWED =
    "core says the join can be cancelled and then that it can't, which turns Back's cancel on and off"

/** Why the saved codes' list may run again after a delete. */
internal const val DELETE_DISABLES_ROWS =
    "a delete disables the saved codes' rows while it runs, and the list loses the code when it ends"

/** Why the welcome's list of libraries may run again as the first read answers. */
internal const val WELCOME_GAINS_LIST =
    "the list shows nothing until the first read answers with a library to list, and runs again to show it; the " +
        "container's name counts that list's layout too"

/** Why a call may lay the window out in more frames. */
internal const val SCREENS_OF_A_CALL =
    "the call's screens and the lines core reports follow one another, and each lays out in its own frame"

/** Why a dialog's action button may run again. */
internal const val ACTION_OFF_WHILE_SAVED =
    "the dialog's action button runs again as it disables while the dialog makes its change"

/** Why a dialog's text field may run again. */
internal const val FIELD_SHOWS_TYPED =
    "the field runs again to show the typed name"

/** Why an invite's row may run again. */
internal const val INVITE_ROW_NEW_ACTION =
    "InviteRow runs for the invite's new state and gives its row a tap action for that invite, so the row runs again"

/** Why the Library page's rows may run again for a rename. */
internal const val LIBRARY_PAGE_READS =
    "each row reads the value it shows, so the Sync row runs for each state of the rename's sync pass and the Name " +
        "row for the new name"

/** Why a row of a change may run again. */
internal const val ROW_SHOWS_EACH_STATE = "the row shows the change waiting and then done, refused or stopped"

/** Why the restore code runs again as it is made. */
internal const val RESTORE_CODE_IS_MADE =
    "the section shows the spinner while the code is made and then the masked code"

/** Why a person's rows may run again for a new name. */
internal const val NAME_AND_INITIALS =
    "the name row shows the new name, and the picture row the initials of that name"

/** Why the picture rows may run again. */
internal const val PICTURE_ROWS_SAVE =
    "PictureRows disables its rows while the picture is saved and enables them after, and the row shows the " +
        "new picture"

/** Why an avatar may run again. */
internal const val AVATAR_NEW_PICTURE =
    "the avatar runs again to show the person's new picture"

/** Why the role button may run again. */
internal const val ROLE_BUTTON_NEW_ACTION =
    "the role card gives the role button a new action for each member it reads, and the finished change's " +
        "Dismiss button composes"

/** Why the rows of a person's page may run again. */
internal const val PERSON_PAGE_ROWS =
    "the role card runs for the member and for each state of the change, and gives its role and Remove rows a " +
        "new action or control each time"

/** Why a heading's count may run again. */
internal const val SECTION_COUNT_ANSWERS =
    "the heading's count shows nothing until the section's read answers, and runs again for each answer"

/** Why a role's line may run again. */
internal const val ROLE_LINE_CHANGES =
    "the role row's line changes to the new role"

/** Why a library row's menu button may run again. */
internal const val ROW_MENU_OFF_WHILE_REMOVING =
    "the list disables each ⋮ button while a removal runs and enables it after"

/** Why a button may run twice as a playlist is made. */
internal const val PLAY_AFTER_CREATE =
    "the dialog's Create button disables while core makes the playlist, and the new page's Play button composes"

/** Why the Settings list's rows may run again. */
internal const val SETTINGS_ROWS_ANSWER =
    "the Library row's line and the Storage row's line change as SettingsScreen's reads answer, after the list " +
        "shows"

/** Why a button may run again as a name is added. */
internal const val ADDED_NAME_BUTTONS =
    "the Add button disables as the added name empties its field, and the added name's Remove button composes"

/** Why a field may run again as a name is added. */
internal const val ADDED_NAME_FIELDS =
    "the added name's field composes, and the field that adds one runs again to show it is empty"

/** Why the Activity button may run again. */
internal const val ACTIVITY_LOOK_CHANGES =
    "AndroidActivityButton runs for each change of what it shows: whether bytes move, whether a queue is held and " +
        "whether a problem waits"

/** Why the library's person menu runs twice as a library opens. */
internal const val DRAWS_AFTER_ADMIN_READ =
    "PersonMenu draws nothing until its read of whether the person is an admin answers, so it runs for the " +
        "empty read and again for the answer"

/** Why the playlists' page content may run again as the list returns. */
internal const val LIST_RETURNS_WITH_CAN_CREATE_READ =
    "the list opens again on return and passes LibraryPageContent a new message, action and rows when its read of " +
        "whether the person can make a playlist answers; the cause of a third run is not found"

/** Why a dialog's composable may run twice in one interaction. */
internal const val DIALOG_OPENS_AND_CLOSES = "the dialog composes when its row opens it and again when a choice closes it"

/** Why the Pinning screen's summary line may run again. */
internal const val PIN_SUMMARY_CHANGES =
    "the line changes as the queue goes from paused to queued to pinning, and is gone once nothing is queued"

/** Why a list's body may run twice as its page opens. */
internal const val BODY_WAITS_FOR_COUNT =
    "the body draws nothing until the list's count answers, and runs again to draw the list"

/** Why a page that confirms a deletion runs again. */
internal const val DELETE_CONFIRMATION_OPENS_AND_CLOSES =
    "the confirmation opens and then closes, and its composable reads the open state, so it runs once for each"

/** Why every row of a reorderable list runs when a person holds one. */
internal const val DRAG_HANDLE_READS_DRAG_STATE =
    "the reorder library's drag handle reads the list's drag state where it draws the row, so holding one row runs " +
        "the row of every other"

/** Why a playlist's entry runs when the person holds it and its neighbour is removed. */
internal const val HELD_ENTRY_LIFTS_AND_LANDS =
    "holding the entry lifts it and letting go sets it down, one run each, and the removal runs the entry whose " +
        "move buttons change"

/** Why a playlist's page runs again after a removal. */
internal const val HEAD_AND_ENTRIES_ANSWER_ONE_AFTER_THE_OTHER =
    "core answers the playlist's head and its entries one after the other, and the screen reads each answer where " +
        "it draws the page"

/** Why a playlist's page runs again as it opens. */
internal const val PAGE_OPENS_BEFORE_ITS_ANSWERS =
    "the page opens before core's answers for the playlist's head and its entries reach it, and the screen reads " +
        "each answer where it draws the page"
