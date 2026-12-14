package fm.bae.app.ui.work

/**
 * The budget entries of the welcome's restore, saved-code and join interactions that [LibraryScreenBudgets] does not
 * list, which [WorkBudgets] adds to its own, each at the count measured in its interaction.
 */
internal object WelcomeRestoreBudgets {
    private const val MEASURED_OVER_DEFAULT = "the count measured in this interaction; no reason for work over the default is known"

    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("OnboardingProgress", Interaction.ADD_DEVICE_WITH_RESTORE_CODE, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("PersonMenu", Interaction.ADD_DEVICE_WITH_RESTORE_CODE, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("RunningStep", Interaction.ADD_DEVICE_WITH_RESTORE_CODE, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("SavedCodesSection", Interaction.DELETE_SAVED_CODE, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidMenu", Interaction.DELETE_SAVED_CODE_ASKED, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidMenuEntry", Interaction.DELETE_SAVED_CODE_ASKED, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("AndroidMoreMenu", Interaction.DELETE_SAVED_CODE_ASKED, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("OnboardingProgress", Interaction.RESTORE_SAVED_CODE, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
            WorkBudgets.Exception("PersonMenu", Interaction.RESTORE_SAVED_CODE, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            WorkBudgets.Exception("RunningStep", Interaction.RESTORE_SAVED_CODE, Work.COMPOSITIONS, 2, CANCEL_ARRIVES),
        )

    val frameExceptions: List<WorkBudgets.FrameException> =
        listOf(
            WorkBudgets.FrameException(Interaction.DELETE_SAVED_CODE_ASKED, 4, MENU_THEN_DIALOG),
        )
}
