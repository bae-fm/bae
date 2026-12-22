package fm.bae.app.ui.work

/**
 * The budget entries of the welcome's restore, saved-code and join interactions that [LibraryScreenBudgets] does not
 * list, which [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object WelcomeRestoreBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception(
                "AndroidWelcomeLibraryListContainer",
                Interaction.LEAVE_RESTORE_UNFINISHED,
                Work.COMPOSITIONS,
                2,
                WELCOME_GAINS_LIST,
            ),
            WorkBudgets.Exception("ListedLibraries", Interaction.LEAVE_RESTORE_UNFINISHED, Work.COMPOSITIONS, 2, WELCOME_GAINS_LIST),
            WorkBudgets.Exception("ReadSavedCodes", Interaction.DELETE_SAVED_CODE, Work.COMPOSITIONS, 2, DELETE_DISABLES_ROWS),
            WorkBudgets.Exception("AndroidMenu", Interaction.DELETE_SAVED_CODE_ASKED, Work.COMPOSITIONS, 2, MENU_OPENS_AND_CLOSES),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(
                Interaction.ENTER_RESTORE_CODE,
                3,
                "the code dialog closes, the welcome lays out behind the credentials dialog, and the dialog focuses its first field",
            ),
            WorkBudgets.FrameException(Interaction.DELETE_SAVED_CODE_ASKED, 4, MENU_THEN_DIALOG),
        )
}
