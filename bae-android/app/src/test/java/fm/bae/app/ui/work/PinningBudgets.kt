package fm.bae.app.ui.work

private const val PIN_STATES =
    "resuming moves the pin from queued to pinning to done, and what shows the pin runs again for each state"

/**
 * The work the Pinning screen's interactions do: an entry for each composable over its default, which the budget
 * table adds to its own.
 */
internal val pinningExceptions: List<WorkBudgets.Exception> =
    listOf(
        WorkBudgets.Exception("DownloadsBody", Interaction.CANCEL_PIN, Work.COMPOSITIONS, 2, MEASURED),
        WorkBudgets.Exception("DownloadsBody", Interaction.OPEN_PINNING, Work.COMPOSITIONS, 4, MEASURED),
        WorkBudgets.Exception("ActivityDismissalsPruned", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, MEASURED),
        WorkBudgets.Exception("AndroidButton", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, PINNING_BAR_NEW_ACTION),
        WorkBudgets.Exception("AndroidPinningRow", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 4, PIN_STATES),
        WorkBudgets.Exception("DownloadProgress", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, PIN_STATES),
        WorkBudgets.Exception("DownloadRowState", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 4, PIN_STATES),
        WorkBudgets.Exception("DownloadsBody", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 6, PIN_STATES),
        WorkBudgets.Exception("DownloadsList", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, PIN_STATES),
        WorkBudgets.Exception("DownloadsScreen", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, MEASURED),
    )

internal val pinningFrameExceptions: List<WorkBudgets.FrameException> =
    listOf(
        WorkBudgets.FrameException(Interaction.OPEN_PINNING, 4, MEASURED),
    )
