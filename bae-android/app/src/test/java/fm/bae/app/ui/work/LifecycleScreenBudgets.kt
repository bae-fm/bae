package fm.bae.app.ui.work

/**
 * The budget entries of the screens around opening and closing a library: a failed listing, open or reset, a reset or
 * a restore that the app offers, a reset, restore or removal that stopped partway, and a removal's remaining files.
 * [WorkBudgets] adds them to its own, each at the count measured in its interaction.
 */
internal object LifecycleScreenBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("AndroidProgress", Interaction.CONFIRM_RESET, Work.COMPOSITIONS, 8, PROGRESS_FORMS_AND_STEPS),
            WorkBudgets.Exception("PersonMenu", Interaction.CONFIRM_RESET, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("ResettingScreen", Interaction.CONFIRM_RESET, Work.COMPOSITIONS, 5, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("AndroidProgress", Interaction.FINISH_RESET, Work.COMPOSITIONS, 5, PROGRESS_FORMS_AND_STEPS),
            WorkBudgets.Exception("PersonMenu", Interaction.FINISH_RESET, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("ResettingScreen", Interaction.FINISH_RESET, Work.COMPOSITIONS, 3, SPINNER_GIVES_WAY_TO_STEPS),
            WorkBudgets.Exception("OnboardingProgress", Interaction.FINISH_RESTORE_WITH_CODE, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("PersonMenu", Interaction.FINISH_RESTORE_WITH_CODE, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("RunningStep", Interaction.FINISH_RESTORE_WITH_CODE, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("AndroidActivityButton", Interaction.LEAVE_RESTORE_OFFERED, Work.COMPOSITIONS, 2, ACTIVITY_LOOK_CHANGES),
            WorkBudgets.Exception("PersonMenu", Interaction.LEAVE_RESTORE_OFFERED, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception(
                "AndroidWelcomeLibraries",
                Interaction.LEAVE_RESTORE_UNFINISHED,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
            WorkBudgets.Exception(
                "AndroidWelcomeLibrariesContainer",
                Interaction.LEAVE_RESTORE_UNFINISHED,
                Work.COMPOSITIONS,
                2,
                OPENS_READ_THEN_ANSWER,
            ),
            WorkBudgets.Exception("OnboardingProgress", Interaction.RESTORE_OVER_COPY, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("PersonMenu", Interaction.RESTORE_OVER_COPY, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("RunningStep", Interaction.RESTORE_OVER_COPY, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("AndroidActivityButton", Interaction.RETRY_LIBRARY_LISTING, Work.COMPOSITIONS, 3, ACTIVITY_LOOK_CHANGES),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_LIBRARY_LISTING, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_OPEN, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_REMAINING_FILES, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("AndroidProgress", Interaction.RETRY_RESET, Work.COMPOSITIONS, 5, MEASURED),
            WorkBudgets.Exception("PersonMenu", Interaction.RETRY_RESET, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception("ResettingScreen", Interaction.RETRY_RESET, Work.COMPOSITIONS, 5, MEASURED),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.FINISH_REMOVAL, 5, SCREENS_OF_A_CALL),
        )
}
