package fm.bae.app.core

import fm.bae.app.FakeCoreTestApp
import fm.bae.app.fakecore.OpenedRead

/**
 * Checks, each time the app settles on another screen of the library's back stack, that the screen it settled on
 * before has cancelled its reads, and that a screen that Back uncovers reads again what it read, by name and arguments.
 * A sheet or a dialog covers nothing.
 */
internal class CoveredReads(
    private val app: () -> FakeCoreTestApp,
) {
    /** The back stack and the open reads as the app last settled; [screenKeys] tells one library screen from another. */
    private class Settled(
        val screenKeys: () -> List<Long>,
        val keys: List<Long>,
        val open: List<OpenedRead>,
    )

    private var last: Settled? = null

    /** What each covered screen read, by the key of its entry on the back stack; the library's own has none. */
    private val covered = mutableMapOf<Long?, List<OpenedRead>>()

    /** What the checks found wrong, for the test to fail with once it ends. */
    val failures = mutableListOf<String>()

    fun settled() {
        val screenKeys = app().screenKeys ?: return
        val now = Settled(screenKeys, screenKeys(), app().answerLine.openReads.open())
        val before = last
        last = now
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
        if (from == null || from in now.keys) covered[from] = screenReads
        if (to == null || to in before.keys) {
            val read = checkNotNull(covered.remove(to)) { "the app never settled on the screen $to before covering it" }
            val requests = now.open.map { it.request }
            val missing = read.filter { it.request !in requests }
            if (missing.isNotEmpty()) failures += "the uncovered screen $to doesn't read $missing again"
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
