package fm.bae.app.ui.work

/** A kind of work the counter counts for each composable and View class. */
enum class Work {
    COMPOSITIONS,
    MEASURES,
    PLACEMENTS,
    INTRINSICS,
}

/**
 * The work each composable and View class may do in one interaction. By default it may do what Compose itself does
 * with a composable that has no work of its own in the same place, as [WorkBaselineTest] measures: for each of its
 * instances (the root nodes or Views that did layout work, [WorkCounter.instances]), one composition run, and in each
 * layout frame one measure, one placement and two intrinsic questions; [DIALOG_MEASURES] measures and
 * [DIALOG_PLACEMENTS] placements for an instance in a dialog's window. A composable with no instances in an
 * interaction may run as often as the runs that call it do, and once on its own. The window lays out in at most one
 * frame for the person's input and one for each value the app takes from core.
 *
 * A composable or interaction that needs more than its default has an entry in [exceptions] or [frameExceptions],
 * with why it needs it.
 */
object WorkBudgets {
    /** The measures of an instance in a dialog's window in one frame. */
    const val DIALOG_MEASURES = 3

    /** The placements of an instance in a dialog's window in one frame. */
    const val DIALOG_PLACEMENTS = 2

    /** [name] may do [number] of [work] in [interaction], for [reason]. */
    class Exception(
        val name: String,
        val interaction: Interaction,
        val work: Work,
        val number: Int,
        val reason: String,
    )

    /** [interaction] may lay the window out in [frames] frames, for [reason]. */
    class FrameException(
        val interaction: Interaction,
        val frames: Int,
        val reason: String,
    )

    private val exceptions: List<Exception> =
        listOf(
            Exception("AlbumBarActions", Interaction.OPEN_ALBUM_DETAIL, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE),
            Exception("AlbumDetailScreen", Interaction.OPEN_ALBUM_DETAIL, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
            Exception("AlbumOptionsMenu", Interaction.OPEN_ALBUM_DETAIL, Work.COMPOSITIONS, 2, RUNS_AS_STORAGE_ANSWERS_AFTER_PAGE),
            Exception("AlbumPageBody", Interaction.OPEN_ALBUM_DETAIL, Work.COMPOSITIONS, 2, RUNS_AS_PAGE_ANSWERS),
        )

    private val frameExceptions: List<FrameException> =
        emptyList()

    private class BudgetTable(
        val exceptions: List<Exception>,
        val frameExceptions: List<FrameException>,
    )

    private val tables =
        listOf(
            BudgetTable(exceptions, frameExceptions),
            BudgetTable(settingsExceptions, settingsFrameExceptions),
            BudgetTable(pinningExceptions, pinningFrameExceptions),
            BudgetTable(LibraryScreenBudgets.exceptions, LibraryScreenBudgets.frameExceptions),
            BudgetTable(LibraryMembersBudgets.exceptions, LibraryMembersBudgets.frameExceptions),
            BudgetTable(MemberChangesBudgets.exceptions, MemberChangesBudgets.frameExceptions),
            BudgetTable(WelcomeRestoreBudgets.exceptions, WelcomeRestoreBudgets.frameExceptions),
            BudgetTable(LibraryBrowseBudgets.exceptions, LibraryBrowseBudgets.frameExceptions),
            BudgetTable(LibrarySearchBudgets.exceptions, LibrarySearchBudgets.frameExceptions),
            BudgetTable(PlayerBudgets.exceptions, PlayerBudgets.frameExceptions),
            BudgetTable(PlaylistBudgets.exceptions, PlaylistBudgets.frameExceptions),
            BudgetTable(HistoryBudgets.exceptions, HistoryBudgets.frameExceptions),
            BudgetTable(PersonPageBudgets.exceptions, PersonPageBudgets.frameExceptions),
            BudgetTable(AlbumDetailBudgets.exceptions, AlbumDetailBudgets.frameExceptions),
            BudgetTable(ComposerBudgets.exceptions, ComposerBudgets.frameExceptions),
            BudgetTable(WorkPageBudgets.exceptions, WorkPageBudgets.frameExceptions),
            BudgetTable(
                LifecycleScreenBudgets.exceptions,
                LifecycleScreenBudgets.frameExceptions,
            ),
        )

    private val allExceptions = tables.flatMap(BudgetTable::exceptions)
    private val allFrameExceptions = tables.flatMap(BudgetTable::frameExceptions)

    /** Each composable and View class whose work in [interaction] [counter] found over its budget, with its counts. */
    fun overBudget(
        interaction: Interaction,
        counter: WorkCounter,
    ): List<String> {
        val frames = counter.layoutFrames()
        val over = mutableListOf<String>()
        val frameBudget =
            allFrameExceptions.firstOrNull { it.interaction == interaction }?.frames ?: (1 + counter.handedOnValues())
        if (frames > frameBudget) over += "the window laid out in $frames frames, over its budget of $frameBudget"
        for (name in (counter.compositions().keys + counter.laidOut()).sorted()) {
            val instances = counter.instances(name)
            val counts =
                mapOf(
                    Work.COMPOSITIONS to if (instances == 0) counter.ownCompositions(name) else counter.compositions(name),
                    Work.MEASURES to counter.measures(name),
                    Work.PLACEMENTS to counter.placements(name),
                    Work.INTRINSICS to counter.intrinsics(name),
                )
            val budgets = budgets(name, interaction, instances, counter.dialogInstances(name), frames)
            val exceeded = Work.entries.filter { counts.getValue(it) > budgets.getValue(it) }
            if (exceeded.isNotEmpty()) {
                over +=
                    "$name ($instances instances): " +
                    exceeded.joinToString { "${it.name.lowercase()} ${counts.getValue(it)}, budget ${budgets.getValue(it)}" }
            }
        }
        return over
    }

    private fun budgets(
        name: String,
        interaction: Interaction,
        instances: Int,
        dialogInstances: Int,
        frames: Int,
    ): Map<Work, Int> {
        val measures = instances + (DIALOG_MEASURES - 1) * dialogInstances
        val placements = instances + (DIALOG_PLACEMENTS - 1) * dialogInstances
        val defaults =
            mapOf(
                Work.COMPOSITIONS to maxOf(instances, 1),
                Work.MEASURES to measures * frames,
                Work.PLACEMENTS to placements * frames,
                Work.INTRINSICS to 2 * instances * frames,
            )
        val excepted =
            allExceptions.filter { it.name == name && it.interaction == interaction }.associate { it.work to it.number }
        return defaults + excepted
    }
}
