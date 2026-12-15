package fm.bae.app.ui.work

/**
 * The budget entries of the screens that list the device's libraries and welcome a device with none: the Libraries
 * screen and the welcome, which [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object LibraryScreenBudgets {
    private const val MEASURED_OVER_DEFAULT = "the count measured in this interaction; no reason for work over the default is known"
    private const val DRAWS_STORAGE = "each row of the welcome shows its library's storage location, which takes this frame"
    private const val SHOWS_EACH_STATE =
        "the join's screen composes for the tap and for each state core says before it waits for approval"
    private const val SHOWS_SAVED_CODE =
        "the welcome lists the removed library's saved restore code, a row with a menu and its storage location"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception(
                "AndroidIconButton",
                Interaction.ASK_TO_REMOVE_OTHER_LIBRARY,
                Work.COMPOSITIONS,
                3,
                ROW_MENU_OFF_WHILE_REMOVING,
            ),
            WorkBudgets.Exception(
                "AndroidMenu",
                Interaction.ASK_TO_REMOVE_OTHER_LIBRARY,
                Work.COMPOSITIONS,
                2,
                ROW_MENU_AND_MENU_AS_QUESTION_SHOWS,
            ),
            WorkBudgets.Exception("AndroidMoreMenu", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 3, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryMenu", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 3, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryRow", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryRowEnd", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 3, REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidRow", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("AddLibraryRow", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 2, REMOVAL_STEPS),
            WorkBudgets.Exception("ReadSavedCodes", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 2, SHOWS_SAVED_CODE),
            WorkBudgets.Exception("AndroidRow", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 5, SHOWS_SAVED_CODE),
            WorkBudgets.Exception(
                "AndroidIconButton",
                Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                4,
                ROW_MENU_OFF_WHILE_REMOVING,
            ),
            WorkBudgets.Exception("AndroidMoreMenu", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidRow", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 5, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryMenu", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryRow", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 5, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryRowEnd", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("CancelOnBack", Interaction.JOIN_WITH_INVITE, Work.COMPOSITIONS, 2, BACK_CANCELS_WHILE_ALLOWED),
            WorkBudgets.Exception("AndroidMenu", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 2, ROW_MENU_AND_MENU_AS_QUESTION_SHOWS),
            WorkBudgets.Exception("AndroidRow", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception(
                "AndroidWelcomeLibrariesContainer",
                Interaction.LEAVE_OPEN_LIBRARY,
                Work.COMPOSITIONS,
                2,
                WELCOME_GAINS_LIST,
            ),
            WorkBudgets.Exception("ListedLibraries", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 2, WELCOME_GAINS_LIST),
            WorkBudgets.Exception("AddLibraryRow", Interaction.LEAVE_OPEN_LIBRARY, Work.COMPOSITIONS, 2, REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidMenu", Interaction.OPEN_LIBRARIES, Work.COMPOSITIONS, 2, CLOSED_MENUS),
            WorkBudgets.Exception("PersonMenu", Interaction.SWITCH_LIBRARY, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, 5, REMOVAL_STEPS),
            WorkBudgets.FrameException(Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, 3, REMOVAL_STEPS),
            WorkBudgets.FrameException(Interaction.ENTER_INVITE, 3, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.JOIN_WITH_INVITE, 4, SHOWS_EACH_STATE),
            WorkBudgets.FrameException(Interaction.LEAVE_OPEN_LIBRARY, 7, DRAWS_STORAGE),
            WorkBudgets.FrameException(Interaction.OPEN_ADD_LIBRARY, 33, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.OPEN_LIBRARIES, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.OPEN_LIBRARY_DETAILS, 36, SHEET_SLIDES_UP),
        )
}
