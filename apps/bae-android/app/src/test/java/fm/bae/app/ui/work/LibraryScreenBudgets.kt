package fm.bae.app.ui.work

/**
 * The budget entries of the screens that list the device's libraries and welcome a device with none: the Libraries
 * screen and the welcome, which [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object LibraryScreenBudgets {
    private const val MEASURED_OVER_DEFAULT = "the count measured in this interaction; no reason for work over the default is known"
    private const val INVITE_LOOKUP =
        "the code dialog closes before the host answers whether a join is under way, then the name form appears"

    private const val WELCOME_ASKS_TO_REMOVE =
        "the menu closes, the library row shows the open in progress, and the confirmation appears after the host answers"
    private const val ADD_ROW_DURING_REMOVAL_CHECK =
        "the Add library row disables while the host checks for unsent changes and enables when the answer arrives"

    private const val OTHER_LIBRARY_REMOVED =
        "the rows show the removal in progress and then the updated library list"
    private const val OTHER_LIBRARY_REMOVAL_FAILED =
        "the confirmation closes, the rows disable their menus during removal, and the menus return when the failure dialog opens"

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
            WorkBudgets.Exception(
                "AndroidWelcomeLibraryMenu",
                Interaction.ASK_TO_REMOVE_OTHER_LIBRARY,
                Work.COMPOSITIONS,
                3,
                REMOVAL_STEPS,
            ),
            WorkBudgets.Exception("LibraryRow", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("LibraryRowEnd", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 3, REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidRow", Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception(
                "AndroidMenu",
                Interaction.ASK_TO_REMOVE_WELCOME_LIBRARY,
                Work.COMPOSITIONS,
                2,
                ROW_MENU_AND_MENU_AS_QUESTION_SHOWS,
            ),
            WorkBudgets.Exception(
                "AddLibraryRow",
                Interaction.ASK_TO_REMOVE_WELCOME_LIBRARY,
                Work.COMPOSITIONS,
                2,
                ADD_ROW_DURING_REMOVAL_CHECK,
            ),
            WorkBudgets.Exception("AndroidRow", Interaction.ASK_TO_REMOVE_WELCOME_LIBRARY, Work.COMPOSITIONS, 4, WELCOME_ASKS_TO_REMOVE),
            WorkBudgets.Exception("AddLibraryRow", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 2, REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidRow", Interaction.CONFIRM_LIBRARY_REMOVAL, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception(
                "AndroidIconButton",
                Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                4,
                OTHER_LIBRARY_REMOVED,
            ),
            WorkBudgets.Exception(
                "AndroidMoreMenu",
                Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                4,
                OTHER_LIBRARY_REMOVED,
            ),
            WorkBudgets.Exception("AndroidRow", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 5, OTHER_LIBRARY_REMOVED),
            WorkBudgets.Exception(
                "AndroidWelcomeLibraryMenu",
                Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                4,
                OTHER_LIBRARY_REMOVED,
            ),
            WorkBudgets.Exception("LibraryRow", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 5, OTHER_LIBRARY_REMOVED),
            WorkBudgets.Exception("LibraryRowEnd", Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 4, OTHER_LIBRARY_REMOVED),
            WorkBudgets.Exception(
                "AndroidIconButton",
                Interaction.FAIL_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                6,
                OTHER_LIBRARY_REMOVAL_FAILED,
            ),
            WorkBudgets.Exception(
                "AndroidMoreMenu",
                Interaction.FAIL_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                6,
                OTHER_LIBRARY_REMOVAL_FAILED,
            ),
            WorkBudgets.Exception("AndroidRow", Interaction.FAIL_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 8, OTHER_LIBRARY_REMOVAL_FAILED),
            WorkBudgets.Exception(
                "AndroidWelcomeLibraryMenu",
                Interaction.FAIL_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                6,
                OTHER_LIBRARY_REMOVAL_FAILED,
            ),
            WorkBudgets.Exception("LibraryRow", Interaction.FAIL_OTHER_LIBRARY_REMOVAL, Work.COMPOSITIONS, 8, OTHER_LIBRARY_REMOVAL_FAILED),
            WorkBudgets.Exception(
                "LibraryRowEnd",
                Interaction.FAIL_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                6,
                OTHER_LIBRARY_REMOVAL_FAILED,
            ),
            WorkBudgets.Exception(
                "PendingRemovalHost",
                Interaction.FAIL_OTHER_LIBRARY_REMOVAL,
                Work.COMPOSITIONS,
                2,
                OTHER_LIBRARY_REMOVAL_FAILED,
            ),
            WorkBudgets.Exception("AndroidMenu", Interaction.OPEN_LIBRARIES, Work.COMPOSITIONS, 2, CLOSED_MENUS),
        ) + listOf(Interaction.LEAVE_OPEN_LIBRARY, Interaction.FAIL_TO_CLOSE_LEFT_LIBRARY).flatMap(::leavingTheOpenLibrary)

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.FAIL_TO_CLOSE_BEFORE_RESTORE, 2, CLOSE_FAILURE_SHOWS),
            WorkBudgets.FrameException(Interaction.FAIL_TO_CLOSE_LEFT_LIBRARY, 8, CLOSE_FAILURE_SHOWS),
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_OTHER_LIBRARY, 5, REMOVAL_STEPS),
            WorkBudgets.FrameException(Interaction.ASK_TO_REMOVE_WELCOME_LIBRARY, 5, WELCOME_ASKS_TO_REMOVE),
            WorkBudgets.FrameException(Interaction.FAIL_OTHER_LIBRARY_REMOVAL, 4, OTHER_LIBRARY_REMOVAL_FAILED),
            WorkBudgets.FrameException(Interaction.ENTER_INVITE, 3, INVITE_LOOKUP),
            WorkBudgets.FrameException(Interaction.OPEN_ADD_LIBRARY, 33, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.OPEN_LIBRARIES, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.FrameException(Interaction.OPEN_LIBRARY_DETAILS, 37, SHEET_SLIDES_UP),
        )

    /** The entries of [leave], a way of leaving the open library from the Libraries screen. */
    private fun leavingTheOpenLibrary(leave: BudgetedInteraction): List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidMenu", leave, Work.COMPOSITIONS, 2, ROW_MENU_AND_MENU_AS_QUESTION_SHOWS),
            WorkBudgets.Exception("AndroidRow", leave, Work.COMPOSITIONS, 4, REMOVAL_STEPS),
            WorkBudgets.Exception("AndroidWelcomeLibraryListContainer", leave, Work.COMPOSITIONS, 2, WELCOME_GAINS_LIST),
            WorkBudgets.Exception("ListedLibraries", leave, Work.COMPOSITIONS, 2, WELCOME_GAINS_LIST),
            WorkBudgets.Exception("AddLibraryRow", leave, Work.COMPOSITIONS, 2, REMOVAL_STEPS),
        )
}
