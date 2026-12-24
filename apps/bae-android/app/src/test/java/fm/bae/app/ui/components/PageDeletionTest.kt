package fm.bae.app.ui.components

import android.os.Looper
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.diagnosticDetail
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/**
 * Before deleting, the page shows a confirmation that names the item the page
 * passed to ask. Delete deletes it and leaves the page, Cancel deletes nothing,
 * and after a failed delete the page stays and says why. While a delete is
 * unanswered the page draws what it drew before.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PageDeletionTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun confirmingDeletesAndLeavesThePage() {
        val call = Deleting(failure = null)
        var left = 0
        val deletion = deletion(call) { left++ }

        deletion.ask("Late night")
        assertEquals("Late night", deletion.confirming)
        deletion.confirm()
        shadowOf(Looper.getMainLooper()).idle()

        assertNull(deletion.confirming)
        assertEquals(1, call.deletes)
        assertEquals(1, left)
        assertNull(deletion.error)
    }

    @Test
    fun dismissingDeletesNothing() {
        val call = Deleting(failure = null)
        var left = 0
        val deletion = deletion(call) { left++ }

        deletion.ask("Late night")
        deletion.dismiss()
        shadowOf(Looper.getMainLooper()).idle()

        assertNull(deletion.confirming)
        assertEquals(0, call.deletes)
        assertEquals(0, left)
    }

    @Test
    fun aFailedDeleteStaysOnThePageSayingWhy() {
        val call = Deleting(failure = failure())
        var left = 0
        val deletion = deletion(call) { left++ }

        deletion.ask("Late night")
        deletion.confirm()
        shadowOf(Looper.getMainLooper()).idle()

        assertEquals(1, call.deletes)
        assertEquals(0, left)
        assertEquals(DisplayError("couldn't delete", "changed after planning"), deletion.error)
    }

    @Test
    fun aDeleteThatFailsAfterTheReadsAnsweredShowsWhatTheyAnswer() {
        val answer = CompletableDeferred<Unit>()
        val deletion = deletion({ answer.await() }) {}
        val read = mutableStateOf("Late night")
        compose.setContent { Text(rememberHeldWhileDeleting(deletion, read).value) }

        compose.runOnIdle {
            deletion.confirm()
            read.value = "Gone"
        }
        compose.onNodeWithText("Late night").assertIsDisplayed()
        compose.runOnIdle { answer.completeExceptionally(failure()) }

        compose.onNodeWithText("Gone").assertIsDisplayed()
    }

    @Test
    fun aReadFirstDrawnDuringADeleteShowsWhatItAnsweredAsTheDeleteStarted() {
        val answer = CompletableDeferred<Unit>()
        val deletion = deletion({ answer.await() }) {}
        val read = mutableStateOf("Waiting")
        var drawn by mutableStateOf(false)
        compose.setContent {
            val held = rememberHeldWhileDeleting(deletion, read)
            if (drawn) Text(held.value)
        }

        compose.runOnIdle { read.value = "Late night" }
        compose.runOnIdle {
            deletion.confirm()
            read.value = "Gone"
            drawn = true
        }

        compose.onNodeWithText("Late night").assertIsDisplayed()
    }

    @Test
    fun twoDeletesHoldThePageUntilBothEnd() {
        val answers = listOf(CompletableDeferred<Unit>(), CompletableDeferred<Unit>())
        val unasked = answers.iterator()
        val deletion = deletion({ unasked.next().await() }) {}
        val read = mutableStateOf("Late night")
        compose.setContent { Text(rememberHeldWhileDeleting(deletion, read).value) }

        compose.runOnIdle {
            deletion.confirm()
            deletion.confirm()
            read.value = "Gone"
        }
        compose.runOnIdle { answers[0].completeExceptionally(failure()) }
        compose.onNodeWithText("Late night").assertIsDisplayed()
        compose.runOnIdle { answers[1].completeExceptionally(failure()) }

        compose.onNodeWithText("Gone").assertIsDisplayed()
    }

    private fun failure() = BridgeException.Diagnostic(BridgeErrorCategory.Internal, "changed after planning")

    private fun deletion(
        call: Deleting,
        onDeleted: () -> Unit,
    ) = deletion(call::delete, onDeleted)

    private fun deletion(
        delete: suspend () -> Unit,
        onDeleted: () -> Unit,
    ) = PageDeletion<String>(
        operation = "delete playlist playlist-id",
        errors = TestErrorDisplays,
        scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
        delete = delete,
        onDeleted = onDeleted,
    )

    private data object TestErrorDisplays : ErrorDisplays {
        override fun display(reason: BridgePlaybackErrorReason): DisplayError = error("no playback failure shows here")

        override fun display(error: BridgeException) = DisplayError("couldn't delete", error.diagnosticDetail)

        override fun display(outcome: BridgeSyncRetryOutcome): DisplayError? = null

        override fun display(outcome: BridgePlayOutcome): DisplayError? = null
    }

    /** A delete call that counts its runs and throws [failure] when one is given. */
    private class Deleting(
        private val failure: BridgeException?,
    ) {
        var deletes = 0

        suspend fun delete() {
            deletes++
            failure?.let { throw it }
        }
    }
}
