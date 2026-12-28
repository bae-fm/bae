package fm.bae.app.ui.activity

import fm.bae.app.DisplayError
import fm.bae.app.ui.ActivityProblemId
import fm.bae.app.ui.AppProblem
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_sync.BridgeSyncIndicator

class ActivityProblemsTest {
    private val signIn =
        AppProblem(ActivityProblemId.SIGN_IN_SETTINGS, "Couldn't read the sign-in settings", null, DisplayError("x"))
    private val unread = DisplayError("Could not read sync status")

    @Test
    fun problemsListInThePanelsOrder() {
        val problems = activityProblems(listOf(signIn), failed(), unread, emptySet())

        assertEquals(
            listOf(
                ActivityProblemId.SIGN_IN_SETTINGS,
                ActivityProblemId.SYNC_STATUS_UNREAD,
                ActivityProblemId.SYNC_FAILURE,
            ),
            problems.listed,
        )
        assertEquals(problems.listed, problems.shown)
    }

    @Test
    fun aDismissedProblemLeavesShownAndTheRestStay() {
        val problems =
            activityProblems(listOf(signIn), failed(), unread, setOf(ActivityProblemId.SYNC_STATUS_UNREAD))

        assertEquals(
            listOf(ActivityProblemId.SIGN_IN_SETTINGS, ActivityProblemId.SYNC_STATUS_UNREAD, ActivityProblemId.SYNC_FAILURE),
            problems.listed,
        )
        assertEquals(listOf(ActivityProblemId.SIGN_IN_SETTINGS, ActivityProblemId.SYNC_FAILURE), problems.shown)
    }

    @Test
    fun needsAttentionEndsWhenEveryListedProblemIsDismissed() {
        val everything = setOf(ActivityProblemId.SIGN_IN_SETTINGS, ActivityProblemId.SYNC_FAILURE)

        assertFalse(activityProblems(listOf(signIn), failed(), null, everything).needsAttention)
        assertTrue(activityProblems(listOf(signIn), failed(), null, emptySet()).needsAttention)
    }

    @Test
    fun aNewKindOfProblemIsShownAmongDismissedOnes() {
        val dismissed = setOf(ActivityProblemId.SIGN_IN_SETTINGS)

        assertFalse(activityProblems(listOf(signIn), settled(), null, dismissed).needsAttention)
        assertTrue(activityProblems(listOf(signIn), settled(), unread, dismissed).needsAttention)
    }

    @Test
    fun aFullDiskListsAfterSyncsFailureAndADismissalTakesItOut() {
        val full = failed().copy(fullDisk = BridgeException.Diagnostic(BridgeErrorCategory.DiskFull, "no space left"))

        assertEquals(
            listOf(ActivityProblemId.SYNC_FAILURE, ActivityProblemId.FULL_DISK),
            activityProblems(emptyList(), full, null, emptySet()).listed,
        )
        assertEquals(
            listOf(ActivityProblemId.SYNC_FAILURE),
            activityProblems(emptyList(), full, null, setOf(ActivityProblemId.FULL_DISK)).shown,
        )
    }

    @Test
    fun nothingListedWhileNothingIsWrong() {
        val problems = activityProblems(emptyList(), null, null, emptySet())

        assertEquals(emptyList<ActivityProblemId>(), problems.listed)
        assertFalse(problems.needsAttention)
    }

    private fun failed() = settled().copy(failure = BridgeException.Diagnostic(BridgeErrorCategory.Database, "offline"))

    private fun settled() = BridgeSyncIndicator(spins = false, held = false, metadataWaiting = false, failure = null, fullDisk = null)
}
