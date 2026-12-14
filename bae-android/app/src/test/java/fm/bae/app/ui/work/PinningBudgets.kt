package fm.bae.app.ui.work

/**
 * The work the Pinning screen's interactions do: an entry for each composable over its default, which the budget
 * table adds to its own.
 */
internal val pinningExceptions: List<WorkBudgets.Exception> =
    listOf(
        WorkBudgets.Exception("DownloadsBody", Interaction.CANCEL_PIN, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("DownloadsBody", Interaction.OPEN_PINNING, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("ActivityDismissalsPruned", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("AndroidButton", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("AndroidPinningRow", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("DownloadRowState", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("DownloadsBody", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 5, MEASURED),
        WorkBudgets.Exception("DownloadsList", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("DownloadsScreen", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, MEASURED),
    )

internal val pinningFrameExceptions: List<WorkBudgets.FrameException> =
    listOf(
        WorkBudgets.FrameException(Interaction.OPEN_PINNING, 4, MEASURED),
        WorkBudgets.FrameException(Interaction.RESUME_PINNING, 3, MEASURED),
    )
