package fm.bae.app.ui.work

/**
 * The work the Pinning screen's interactions do: an entry for each composable over its default, which the budget
 * table adds to its own.
 */
private const val VALUE_OR_MODIFIER = "returns a value or a modifier and emits no node; it runs with each run of its caller"
private const val INSIDE_CALLER = "has no root node that counts layout in this interaction; no reason for work over the default is known"
private const val ROW_BEFORE_REMOVAL =
    "the queue's counts can arrive before the rows' count does, and the row being cancelled then runs once more"
private const val MEASURED_OVER_DEFAULT = "the count measured as the interaction runs; no reason for work over the default is known"

internal val pinningNoRootNode: List<WorkBudgets.NoRootNode> =
    listOf(
        WorkBudgets.NoRootNode("AndroidMenu", Interaction.BACK_FROM_PINNING, 3, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidNowPlayingBarContainer", Interaction.BACK_FROM_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("androidMenuColor", Interaction.BACK_FROM_PINNING, 3, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("color", Interaction.BACK_FROM_PINNING, 2, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberHeadingCollapse", Interaction.BACK_FROM_PINNING, 3, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberLibraryPage", Interaction.BACK_FROM_PINNING, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberScreenScope", Interaction.BACK_FROM_PINNING, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberScreenSlots", Interaction.BACK_FROM_PINNING, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("ActivityDismissalsPruned", Interaction.CANCEL_PIN, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidButton", Interaction.CANCEL_PIN, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidPinningBar", Interaction.CANCEL_PIN, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidPinningRow", Interaction.CANCEL_PIN, 1, ROW_BEFORE_REMOVAL),
        WorkBudgets.NoRootNode("AndroidStoragePinning", Interaction.CANCEL_PIN, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("DownloadRowState", Interaction.CANCEL_PIN, 1, ROW_BEFORE_REMOVAL),
        WorkBudgets.NoRootNode("DownloadsScreen", Interaction.CANCEL_PIN, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("disabledContent", Interaction.CANCEL_PIN, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberScreenRows", Interaction.CANCEL_PIN, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("textColors", Interaction.CANCEL_PIN, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("ReportVisibleRows", Interaction.OPEN_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("color", Interaction.OPEN_PINNING, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("disabledContent", Interaction.OPEN_PINNING, 2, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberScreenRows", Interaction.OPEN_PINNING, 1, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("textColors", Interaction.OPEN_PINNING, 2, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("ActivityDismissalsPruned", Interaction.RESUME_PINNING, 3, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidInlineIconButton", Interaction.RESUME_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidPinningBar", Interaction.RESUME_PINNING, 3, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidStoragePinning", Interaction.RESUME_PINNING, 3, INSIDE_CALLER),
        WorkBudgets.NoRootNode("DownloadsScreen", Interaction.RESUME_PINNING, 3, INSIDE_CALLER),
        WorkBudgets.NoRootNode("disabledContent", Interaction.RESUME_PINNING, 3, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("rememberScreenRows", Interaction.RESUME_PINNING, 3, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("textColors", Interaction.RESUME_PINNING, 3, VALUE_OR_MODIFIER),
        WorkBudgets.NoRootNode("AndroidPinsAtOnce", Interaction.SET_PINS_AT_ONCE_ON_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidSegmentedControl", Interaction.SET_PINS_AT_ONCE_ON_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("AndroidStoragePinning", Interaction.SET_PINS_AT_ONCE_ON_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("DownloadsScreen", Interaction.SET_PINS_AT_ONCE_ON_PINNING, 1, INSIDE_CALLER),
        WorkBudgets.NoRootNode("rememberScreenRows", Interaction.SET_PINS_AT_ONCE_ON_PINNING, 1, VALUE_OR_MODIFIER),
    )

internal val pinningExceptions: List<WorkBudgets.Exception> =
    listOf(
        WorkBudgets.Exception("AndroidIconButton", Interaction.BACK_FROM_PINNING, Work.COMPOSITIONS, 6, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("DownloadsBody", Interaction.CANCEL_PIN, Work.COMPOSITIONS, 2, ROW_BEFORE_REMOVAL),
        WorkBudgets.Exception("AndroidIconButton", Interaction.OPEN_PINNING, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("DownloadsBody", Interaction.OPEN_PINNING, Work.COMPOSITIONS, 4, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("AndroidButton", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 3, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("AndroidPinningRow", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("DownloadRowState", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("DownloadsBody", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 5, MEASURED_OVER_DEFAULT),
        WorkBudgets.Exception("DownloadsList", Interaction.RESUME_PINNING, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
    )

internal val pinningFrameExceptions: List<WorkBudgets.FrameException> =
    listOf(
        WorkBudgets.FrameException(Interaction.BACK_FROM_PINNING, 3, MEASURED_OVER_DEFAULT),
        WorkBudgets.FrameException(Interaction.OPEN_PINNING, 4, MEASURED_OVER_DEFAULT),
        WorkBudgets.FrameException(Interaction.RESUME_PINNING, 3, MEASURED_OVER_DEFAULT),
    )
