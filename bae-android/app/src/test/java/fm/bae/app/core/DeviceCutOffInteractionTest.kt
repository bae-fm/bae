package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * Each interaction of the two dialogs that cut off a removed device, in the app's own activity on the real core, on a
 * library on Dropbox: the step at the provider, which the removal shows, and the retry after a confirmation that
 * changed nothing.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = DropboxSecondDeviceTestApp::class, qualifiers = "w411dp-h914dp")
class DeviceCutOffInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun notYetClosesTheProviderStep() {
        removeTheSecondDevice()

        val counter = compose.counting { compose.clickText("Not yet") }

        compose.onNodeWithText(PROVIDER_STEP).assertDoesNotExist()
        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertWithinBudget(Interaction.PUT_OFF_CUT_OFF, counter)
    }

    @Test
    fun confirmingCutsTheDeviceOff() {
        removeTheSecondDevice()

        val counter = compose.counting { compose.clickText("I cut off this device") }

        compose.onNodeWithText(PROVIDER_STEP).assertDoesNotExist()
        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertWithinBudget(Interaction.CONFIRM_CUT_OFF, counter)
    }

    @Test
    fun confirmingBeforeTheRemovalSyncsAsksToRetry() {
        removeTheSecondDeviceWhileSyncWaits()

        val counter =
            compose.counting {
                compose.clickText("I cut off this device")
                compose.waitForText(RETRY_TITLE)
            }

        compose.onNodeWithText("Try again after the next sync.").assertIsDisplayed()
        assertWithinBudget(Interaction.CONFIRM_CUT_OFF_TOO_EARLY, counter)
    }

    @Test
    fun retryAfterTheRemovalSyncsCutsTheDeviceOff() {
        confirmTooEarly()
        // Ends sync's wait, and the pass it runs takes the removal to the folder.
        compose.awaitSync()

        val counter = compose.counting { compose.clickText("Retry") }

        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertWithinBudget(Interaction.RETRY_CUT_OFF, counter)
    }

    @Test
    fun notYetClosesTheRetry() {
        confirmTooEarly()

        val counter = compose.counting { compose.clickText("Not yet") }

        compose.onNodeWithText(RETRY_TITLE).assertDoesNotExist()
        assertWithinBudget(Interaction.PUT_OFF_CUT_OFF_RETRY, counter)
    }

    @Test
    @Config(application = DropboxSecondMemberTestApp::class)
    fun closeClosesTheProviderStepOfAnotherPersonsDevice() {
        compose.startOnTheLibrary()
        compose.openPeople()
        compose.clickText(SECOND_PERSON)
        compose.waitForText("Remove from library")
        removeTheDeviceShown()
        compose.awaitSync()
        compose.onNodeWithText("I cut off this device").assertDoesNotExist()

        val counter = compose.counting { compose.clickText("Close") }

        compose.onNodeWithText(PROVIDER_STEP).assertDoesNotExist()
        assertWithinBudget(Interaction.CLOSE_PROVIDER_STEP, counter)
    }

    /**
     * Removes [SECOND_DEVICE], the app's person's own, waits for the step at the provider, and for the removal to have
     * synced, which the confirmation needs.
     */
    private fun removeTheSecondDevice() {
        compose.startOnTheLibrary()
        compose.openPeople()
        compose.clickText("Devices")
        compose.waitForText(SECOND_DEVICE)
        removeTheDeviceShown()
        compose.awaitSync()
    }

    /** Removes the one device whose menu the page shows, and waits for the step at the provider. */
    private fun removeTheDeviceShown() {
        compose.onNodeWithContentDescription("More").performClick()
        compose.waitForIdle()
        compose.clickText("Remove…")
        compose.clickText("Remove")
        compose.waitUntilShows(hasText(PROVIDER_STEP))
    }

    /**
     * Removes [SECOND_DEVICE] while sync waits out the failures of a time the phone was offline, so the removal stays
     * on the phone until the person's next sync, and waits for the step at the provider.
     */
    private fun removeTheSecondDeviceWhileSyncWaits() {
        compose.startOnTheLibrary()
        compose.openPeople()
        compose.clickText("Devices")
        compose.waitForText(SECOND_DEVICE)
        val host = (compose.activity.application as BaeTestApp).host
        val sync = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }.appHandle.sync()
        host.setTestDropboxOnline(false)
        // Each failed pass doubles the wait before the next, so sync makes none of its own for minutes.
        repeat(OFFLINE_PASSES) { waiting { sync.retryNow() } }
        host.setTestDropboxOnline(true)
        removeTheDeviceShown()
    }

    /** Confirms the cut-off of [SECOND_DEVICE] while its removal hasn't synced, and waits for the retry. */
    private fun confirmTooEarly() {
        removeTheSecondDeviceWhileSyncWaits()
        compose.clickText("I cut off this device")
        compose.waitForText(RETRY_TITLE)
    }

    private companion object {
        /** Failed passes enough that sync's wait after the last is over four minutes. */
        const val OFFLINE_PASSES = 9

        const val PROVIDER_STEP = "Remove bae’s access in the provider’s account settings."
        const val RETRY_TITLE = "The removal has not reached this device yet"
    }
}
