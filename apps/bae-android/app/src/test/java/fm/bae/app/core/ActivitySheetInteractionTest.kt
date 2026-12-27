package fm.bae.app.core

import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_sync.BridgeSyncIndicator

private const val FULL_DISK_CAUSE = "No space left on device (os error 28)"

/** The person's interaction with a problem in the Activity sheet, in the app's own activity over a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class ActivitySheetInteractionTest : InteractionOnFake() {
    @Test
    fun aFullDiskOpensItsLineAndCauses() {
        openLibrary()
        handle.syncIndicator.deliver(
            BridgeSyncIndicator(
                moving = false,
                held = false,
                failure = null,
                fullDisk = BridgeException.Diagnostic(BridgeErrorCategory.DiskFull, FULL_DISK_CAUSE),
            ),
        )
        compose.waitForIdle()
        compose.onNodeWithContentDescription("Activity").performClick()
        compose.waitForText("bae could not save a change")
        perform(
            Interaction.SHOW_FULL_DISK_DETAILS,
            action = { compose.onNodeWithText("bae could not save a change").performClick() },
            shows = { compose.waitForText("There is no space left. Free up some space.\n$FULL_DISK_CAUSE") },
        )
    }
}
