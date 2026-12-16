package fm.bae.app.ui.work

/**
 * The budget entries of the screens around opening and closing a library: a failed listing, open or reset, a reset or
 * a restore that the app offers, a reset, restore or removal that stopped partway, and a removal's remaining files.
 * [WorkBudgets] adds them to its own, each at the count measured in its interaction.
 */
internal object LifecycleScreenBudgets {
    val exceptions: List<WorkBudgets.Exception> =
        listOf(
            WorkBudgets.Exception("PersonMenu", Interaction.FINISH_RESTORE_WITH_CODE, Work.COMPOSITIONS, 2, DRAWS_AFTER_ADMIN_READ),
            WorkBudgets.Exception(
                "AndroidWelcomeLibrariesContainer",
                Interaction.LEAVE_RESTORE_UNFINISHED,
                Work.COMPOSITIONS,
                2,
                WELCOME_GAINS_LIST,
            ),
            WorkBudgets.Exception("ListedLibraries", Interaction.LEAVE_RESTORE_UNFINISHED, Work.COMPOSITIONS, 2, WELCOME_GAINS_LIST),
        )

    val frameExceptions: List<WorkBudgets.FrameException> = emptyList()
}
