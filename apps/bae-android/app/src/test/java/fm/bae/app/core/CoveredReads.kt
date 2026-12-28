package fm.bae.app.core

import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.OpenedRead

/**
 * Checks, each time the app settles on another screen of the library's back stack, that the screen it settled on
 * before has cancelled its reads, and that a screen that Back uncovers reads again what it read, by name and arguments,
 * and shows its last content until its reads answer. A sheet or a dialog covers nothing.
 */
internal class CoveredReads(
    private val app: () -> FakeCoreTestApp,
    /** What the screen shows now. */
    private val content: () -> List<String>,
) {
    /** The back stack and the open reads as the app last settled; [screenKeys] tells one library screen from another. */
    private class Settled(
        val screenKeys: () -> List<Long>,
        val keys: List<Long>,
        val open: List<OpenedRead>,
        val content: List<String>,
    )

    /** What a screen read and showed when the person covered it. */
    private class Covered(
        val reads: List<OpenedRead>,
        val content: List<String>,
    )

    private var last: Settled? = null

    /** What the screen that Back just uncovered showed before its reads answered. */
    private var uncovered: List<String>? = null

    /** Each covered screen, by the key of its entry on the back stack; the library's own has none. */
    private val covered = mutableMapOf<Long?, Covered>()

    /** What the checks found wrong, for the test to fail with once it ends. */
    val failures = mutableListOf<String>()

    /** Notes what a screen that Back uncovered shows, before the fake hands on the answers its reads wait for. */
    fun beforeAnswers() {
        val before = last ?: return
        val screenKeys = app().screenKeys ?: return
        if (uncovered != null || before.screenKeys !== screenKeys) return
        val keys = screenKeys()
        if (keys.lastOrNull() != before.keys.lastOrNull() && isBack(before.keys, keys)) uncovered = content()
    }

    /** Whether the stack [to] ends in a screen that was under the top one of [from]. */
    private fun isBack(
        from: List<Long>,
        to: List<Long>,
    ) = to.lastOrNull().let { top -> top == null || top in from }

    fun settled() {
        val screenKeys = app().screenKeys ?: return
        val now = Settled(screenKeys, screenKeys(), app().answerLine.openReads.open(), content())
        val before = last
        last = now
        val shownBeforeAnswers = uncovered
        uncovered = null
        if (before == null || before.screenKeys !== screenKeys) {
            covered.clear()
            return
        }
        val from = before.keys.lastOrNull()
        val to = now.keys.lastOrNull()
        if (from == to) return
        // The library's session opens its reads before any screen does, so the first open read of a name is the
        // session's, and a screen's read of the same name is its own.
        val session = APP_WIDE.mapNotNull { name -> before.open.firstOrNull { it.name == name } }
        val screenReads = before.open - session.toSet()
        val stillOpen = screenReads.filter { it.isOpen }
        if (stillOpen.isNotEmpty()) failures += "the screen $from, covered or left for $to, still reads $stillOpen"
        if (from == null || from in now.keys) covered[from] = Covered(screenReads, before.content)
        if (isBack(before.keys, now.keys)) checkUncovered(to, now, shownBeforeAnswers)
    }

    private fun checkUncovered(
        key: Long?,
        now: Settled,
        shownBeforeAnswers: List<String>?,
    ) {
        val screen = checkNotNull(covered.remove(key)) { "the app never settled on the screen $key before covering it" }
        val requests = now.open.map { it.request }
        val missing = screen.reads.filter { it.request !in requests }
        if (missing.isNotEmpty()) failures += "the uncovered screen $key doesn't read $missing again"
        // A change that the covered screen made, such as a setting, shows at once on the uncovered one. Anything
        // else it shows that it does not keep showing, such as a loading state, fails.
        if (shownBeforeAnswers == null) {
            failures += "the harness never saw the uncovered screen $key before its reads answered"
        } else if (shownBeforeAnswers != screen.content && shownBeforeAnswers != now.content) {
            failures +=
                "the uncovered screen $key shows neither its last content nor what its reads answer: " +
                "it lacks ${screen.content - shownBeforeAnswers.toSet()} and adds " +
                "${shownBeforeAnswers - screen.content.toSet()}"
        }
    }

    private companion object {
        /** The reads the app keeps open while the library is open, whichever screen shows. */
        val APP_WIDE =
            listOf(
                "subscribeConfig",
                "subscribeRecordedStorage",
                "subscribeDownloadCounts",
                "subscribeUnmeteredOnly",
                "subscribeSyncStatus",
                "subscribeSyncIndicator",
                "subscribeSyncing",
                "subscribeUploadingLine",
                "subscribePinningLine",
                "subscribeDownloadingMetadataLine",
                "subscribePlaybackValues",
                "subscribePlaybackTimeline",
                "subscribeCastReceivers",
                "subscribeCastPickerListsNothing",
                "subscribeQueueStatus",
                "subscribeUpNext",
                "subscribeSessionUpNext",
                "subscribeMembersView",
                "subscribeMembers",
            )
    }
}
