package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.fakecore.FakeCoreState
import fm.bae.app.fakecore.LifecycleCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeLibraryStanding
import uniffi.bae_bridge_shared.BridgeStandingState
import java.time.Instant

/** Details shows the library's sync status and storage. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryDetailsOpenedTest : LifecycleInteraction() {
    @Test
    fun theSheetShowsTheLibrarysStatus() {
        openLibrary()
        compose.openLibraries()
        compose.onAllNodesWithContentDescription("More")[1].performClick()
        compose.waitForIdle()

        perform(Interaction.OPEN_LIBRARY_DETAILS, { compose.clickText("Details…") }) {
            compose.requireShown("Status")
            compose.requireShown("Synced")
            compose.requireShown("Last synced")
            compose.requireShown("music")
            assertEquals(listOf(LifecycleCall.Standing(SECOND_LIBRARY_ID)), device.calls.filterIsInstance<LifecycleCall.Standing>())
        }
    }

    @Test
    fun theWelcomeSheetShowsUnsentChangesAndLastSync() {
        openLibrary()
        compose.reachWelcome()
        device.standingResult =
            Result.success(BridgeLibraryStanding(BridgeStandingState.UnsentChanges, Instant.ofEpochMilli(FakeCoreState.NOW_MS)))
        compose.onAllNodesWithContentDescription("More")[1].performClick()
        compose.waitForIdle()

        perform(Interaction.OPEN_LIBRARY_DETAILS, { compose.clickText("Details…") }) {
            compose.mainClock.autoAdvance = false
            try {
                compose.mainClock.advanceTimeByFrame()
                compose.onNodeWithText("Unsent changes").assertIsDisplayed()
                compose.onNodeWithText("Status").assertIsDisplayed()
                compose.onNodeWithText("Last synced").assertIsDisplayed()
                compose.onNodeWithText("Provider").assertExists()
            } finally {
                compose.mainClock.autoAdvance = true
            }
            assertEquals(listOf(LifecycleCall.Standing(SECOND_LIBRARY_ID)), device.calls.filterIsInstance<LifecycleCall.Standing>())
        }
    }
}
