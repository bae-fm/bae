package fm.bae.app.ui.work

/**
 * The budget entries of the screens around opening and closing a library: a failed listing, open or reset, a reset or
 * a restore that the app offers, a reset, restore or removal that stopped partway, and a removal's remaining files.
 * [WorkBudgets] adds them to its own, each at the count measured in its interaction.
 */
internal object LifecycleScreenBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("IdleBetweenSteps", Interaction.CONFIRM_RESET, Work.COMPOSITIONS, 4, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("PersonMenu", Interaction.CONFIRM_RESET, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("SpinnerUnlessCounting", Interaction.CONFIRM_RESET, Work.COMPOSITIONS, 4, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("IdleBetweenSteps", Interaction.FINISH_RESET, Work.COMPOSITIONS, 2, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("PersonMenu", Interaction.FINISH_RESET, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("SpinnerUnlessCounting", Interaction.FINISH_RESET, Work.COMPOSITIONS, 2, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("PersonMenu", Interaction.FINISH_RESTORE_WITH_CODE, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("AndroidActivityButton", Interaction.LEAVE_RESTORE_OFFERED, Work.COMPOSITIONS, 2, ACTIVITY_LOOK_CHANGES),
            WorkBudgets.Exception("PersonMenu", Interaction.LEAVE_RESTORE_OFFERED, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception(
                "AndroidWelcomeLibrariesContainer",
                Interaction.LEAVE_RESTORE_UNFINISHED,
                Work.COMPOSITIONS,
                2,
                WELCOME_GAINS_LIST,
            ),
            WorkBudgets.Exception("ListedLibraries", Interaction.LEAVE_RESTORE_UNFINISHED, Work.COMPOSITIONS, 2, WELCOME_GAINS_LIST),
            WorkBudgets.Exception("PersonMenu", Interaction.RESTORE_OVER_COPY, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("AndroidActivityButton", Interaction.RETRY_LIBRARY_LISTING, Work.COMPOSITIONS, 3, ACTIVITY_LOOK_CHANGES),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_LIBRARY_LISTING, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_OPEN, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_REMAINING_FILES, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("IdleBetweenSteps", Interaction.RETRY_RESET, Work.COMPOSITIONS, 2, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_RESET, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("SpinnerUnlessCounting", Interaction.RETRY_RESET, Work.COMPOSITIONS, 2, SPINNER_GIVES_WAY_TO_STEPS),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.FINISH_REMOVAL, 5, SCREENS_OF_A_CALL),
        )
}
