package fm.bae.app.ui.work

/** A kind of work the counter counts for each composable and View class. */
enum class Work {
    COMPOSITIONS,
    MEASURES,
    PLACEMENTS,
    INTRINSICS,
}

/**
 * The work each composable and View class may do in one interaction. By default, for each of its instances (the root
 * nodes or Views that did layout work, [WorkCounter.instances]): one composition run, and in each layout frame one
 * measure, one placement and two intrinsic questions. The window lays out in at most [LAYOUT_FRAMES] frames.
 *
 * A composable that emits no node in an interaction has no instances there, so its budget in that interaction is a
 * number of composition runs in [noRootNode], with why it emits none. A composable or interaction that needs more than
 * its default has an entry in [exceptions] or [frameExceptions], with why it needs it.
 */
object WorkBudgets {
    /** The frames in which the window may lay out in one interaction. */
    const val LAYOUT_FRAMES = 2

    /** [name] emits no node in [interaction], where it may run [compositions] times, for [reason]. */
    class NoRootNode(
        val name: String,
        val interaction: Interaction,
        val compositions: Int,
        val reason: String,
    )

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

    private const val RETURNS_A_VALUE = "returns a value and emits no node; it runs with each run of its caller"
    private const val RETURNS_A_MODIFIER = "returns a modifier and emits no node; it runs with each run of its caller"
    private const val SHOWS_NOTHING = "emits a node only while it has something to show, and shows nothing as the detail opens"
    private const val MEASURED_OVER_DEFAULT = "the count measured as the detail opens; no reason for work over the default is known"

    private const val RUNS_FOR_EACH_PAGE_READ =
        "the page reads the answers of its four reads itself, so it runs once to open and once more for each answer"

    private val noRootNode: List<NoRootNode> =
        Interaction.OPEN_ALBUM_DETAIL.let { open ->
            listOf(
                NoRootNode("ActivateAlbumQueries", open, 5, "runs the page's effects and emits no node"),
                NoRootNode("AlbumPageOverlays", open, 1, "emits the page's dialogs, and none shows as the detail opens"),
                NoRootNode("AlbumDetailPlaceholderBox", open, 1, SHOWS_NOTHING),
                NoRootNode("AndroidDownloadControlContainer", open, 1, SHOWS_NOTHING),
                NoRootNode("AndroidMenu", open, 7, "a closed menu emits no node"),
                NoRootNode("AndroidNowPlayingBarContainer", open, 1, SHOWS_NOTHING),
                NoRootNode("PageDeletionShown", open, 1, SHOWS_NOTHING),
                NoRootNode("BarSubjectSlot", open, 2, "emits the bar's title once the page's head answers, and none before"),
                NoRootNode("ReleaseUnpinShown", open, 1, SHOWS_NOTHING),
                NoRootNode("TrackPlaylistAddShown", open, 1, SHOWS_NOTHING),
                NoRootNode("androidMenuColor", open, 7, RETURNS_A_VALUE),
                NoRootNode("color", open, 3, RETURNS_A_VALUE),
                NoRootNode("disabledContainer", open, 1, RETURNS_A_VALUE),
                NoRootNode("disabledContent", open, 1, RETURNS_A_VALUE),
                NoRootNode("filledColors", open, 1, RETURNS_A_VALUE),
                NoRootNode("loadedAlbum", open, 1, RETURNS_A_VALUE),
                NoRootNode("releaseDetails", open, 5, RETURNS_A_VALUE),
                NoRootNode("releaseReads", open, 5, RETURNS_A_VALUE),
                NoRootNode("releaseStorage", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberAlbumHeart", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberCanCreatePlaylist", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberDetailsOpens", open, 6, RETURNS_A_VALUE),
                NoRootNode("rememberHeaderGone", open, 1, RETURNS_A_VALUE),
                NoRootNode("rememberPageDeletion", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberPositionColumnWidth", open, 1, RETURNS_A_VALUE),
                NoRootNode("rememberReleaseUnpin", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberScreenScope", open, 15, RETURNS_A_VALUE),
                NoRootNode("rememberShownPage", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberShownRating", open, 1, RETURNS_A_VALUE),
                NoRootNode("rememberTrackActions", open, 5, RETURNS_A_VALUE),
                NoRootNode("rememberTrackPlaylistAdd", open, 5, RETURNS_A_VALUE),
                NoRootNode("heldForMenu", open, 6, RETURNS_A_MODIFIER),
                NoRootNode("menuActionsForScreenReaders", open, 6, RETURNS_A_MODIFIER),
                NoRootNode("opensMenuOnLongPress", open, 6, RETURNS_A_MODIFIER),
            )
        }

    private val exceptions: List<Exception> =
        Interaction.OPEN_ALBUM_DETAIL.let { open ->
            listOf(
                Exception("AlbumBarActions", open, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
                Exception("AlbumDetailScreen", open, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_PAGE_READ),
                Exception("AlbumOptionsMenu", open, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
                Exception("AlbumPageBody", open, Work.COMPOSITIONS, 5, RUNS_FOR_EACH_PAGE_READ),
                Exception("AndroidIconButton", open, Work.COMPOSITIONS, 4, MEASURED_OVER_DEFAULT),
                Exception("AndroidTrackRow", open, Work.COMPOSITIONS, 12, MEASURED_OVER_DEFAULT),
                Exception("TransferLinesBlock", open, Work.COMPOSITIONS, 2, MEASURED_OVER_DEFAULT),
            )
        }

    private val frameExceptions: List<FrameException> =
        listOf(FrameException(Interaction.OPEN_ALBUM_DETAIL, 4, MEASURED_OVER_DEFAULT))

    private class BudgetTable(
        val noRootNode: List<NoRootNode>,
        val exceptions: List<Exception>,
        val frameExceptions: List<FrameException>,
    )

    private val tables =
        listOf(
            BudgetTable(noRootNode, exceptions, frameExceptions),
            BudgetTable(settingsNoRootNode, settingsExceptions, settingsFrameExceptions),
            BudgetTable(pinningNoRootNode, pinningExceptions, pinningFrameExceptions),
            BudgetTable(LibraryScreenBudgets.noRootNode, LibraryScreenBudgets.exceptions, LibraryScreenBudgets.frameExceptions),
            BudgetTable(LibraryMembersBudgets.noRootNode, LibraryMembersBudgets.exceptions, LibraryMembersBudgets.frameExceptions),
            BudgetTable(MemberChangesBudgets.noRootNode, MemberChangesBudgets.exceptions, MemberChangesBudgets.frameExceptions),
            BudgetTable(WelcomeRestoreBudgets.noRootNode, WelcomeRestoreBudgets.exceptions, WelcomeRestoreBudgets.frameExceptions),
            BudgetTable(LibraryBrowseBudgets.noRootNode, LibraryBrowseBudgets.exceptions, LibraryBrowseBudgets.frameExceptions),
            BudgetTable(LibrarySearchBudgets.noRootNode, LibrarySearchBudgets.exceptions, LibrarySearchBudgets.frameExceptions),
            BudgetTable(PlayerBudgets.noRootNode, PlayerBudgets.exceptions, PlayerBudgets.frameExceptions),
            BudgetTable(PlaylistBudgets.noRootNode, PlaylistBudgets.exceptions, PlaylistBudgets.frameExceptions),
            BudgetTable(HistoryBudgets.noRootNode, HistoryBudgets.exceptions, HistoryBudgets.frameExceptions),
            BudgetTable(PersonPageBudgets.noRootNode, PersonPageBudgets.exceptions, PersonPageBudgets.frameExceptions),
            BudgetTable(AlbumDetailBudgets.noRootNode, AlbumDetailBudgets.exceptions, AlbumDetailBudgets.frameExceptions),
            BudgetTable(ComposerBudgets.noRootNode, ComposerBudgets.exceptions, ComposerBudgets.frameExceptions),
            BudgetTable(WorkPageBudgets.noRootNode, WorkPageBudgets.exceptions, WorkPageBudgets.frameExceptions),
            BudgetTable(
                LifecycleScreenBudgets.noRootNode,
                LifecycleScreenBudgets.exceptions,
                LifecycleScreenBudgets.frameExceptions,
            ),
        )

    private val allNoRootNode = tables.flatMap(BudgetTable::noRootNode)
    private val allExceptions = tables.flatMap(BudgetTable::exceptions)
    private val allFrameExceptions = tables.flatMap(BudgetTable::frameExceptions)

    /** Each composable and View class whose work in [interaction] [counter] found over its budget, with its counts. */
    fun overBudget(
        interaction: Interaction,
        counter: WorkCounter,
    ): List<String> {
        val frames = counter.layoutFrames()
        val over = mutableListOf<String>()
        val frameBudget = allFrameExceptions.firstOrNull { it.interaction == interaction }?.frames ?: LAYOUT_FRAMES
        if (frames > frameBudget) over += "the window laid out in $frames frames, over its budget of $frameBudget"
        for (name in (counter.compositions().keys + counter.laidOut()).sorted()) {
            val counts =
                mapOf(
                    Work.COMPOSITIONS to counter.compositions(name),
                    Work.MEASURES to counter.measures(name),
                    Work.PLACEMENTS to counter.placements(name),
                    Work.INTRINSICS to counter.intrinsics(name),
                )
            val budgets = budgets(name, interaction, counter.instances(name), frames)
            val exceeded = Work.entries.filter { counts.getValue(it) > budgets.getValue(it) }
            if (exceeded.isNotEmpty()) {
                over +=
                    "$name (${counter.instances(name)} instances): " +
                    exceeded.joinToString { "${it.name.lowercase()} ${counts.getValue(it)}, budget ${budgets.getValue(it)}" }
            }
        }
        return over
    }

    private fun budgets(
        name: String,
        interaction: Interaction,
        instances: Int,
        frames: Int,
    ): Map<Work, Int> {
        val defaults =
            mapOf(
                Work.COMPOSITIONS to
                    (allNoRootNode.firstOrNull { it.name == name && it.interaction == interaction }?.compositions ?: instances),
                Work.MEASURES to instances * frames,
                Work.PLACEMENTS to instances * frames,
                Work.INTRINSICS to 2 * instances * frames,
            )
        val excepted =
            allExceptions.filter { it.name == name && it.interaction == interaction }.associate { it.work to it.number }
        return defaults + excepted
    }
}
