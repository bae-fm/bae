package fm.bae.app.ui.work

private const val PIN_STATES =
    "resuming moves the pin from queued to pinning to done, and what shows the pin runs again for each state"

/**
 * The work the Pinning screen's interactions do: an entry for each composable over its default, which the budget
 * table adds to its own.
 */
internal val pinningExceptions: List<WorkBudgets.Exception> =
    listOf(
        WorkBudgets.Exception("DownloadsBody", Interaction.OPEN_PINNING, Work.COMPOSITIONS, 2, BODY_WAITS_FOR_COUNT),
        WorkBudgets.Exception("QueueSummary", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, PIN_SUMMARY_CHANGES),
    )

internal val pinningFrameExceptions: List<WorkBudgets.FrameException> =
    listOf(
        WorkBudgets.FrameException(Interaction.OPEN_PINNING, 4, MEASURED),
    )
