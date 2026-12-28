package fm.bae.app.core

import android.view.ViewGroup
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.core.view.children
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.ui.components.AndroidProgressRingView
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeMetadataWait
import uniffi.bae_bridge_sync.BridgeActivityRing
import uniffi.bae_bridge_sync.BridgeMetadataActivity
import uniffi.bae_bridge_sync.BridgeRingLine
import uniffi.bae_bridge_sync.BridgeSyncIndicator
import uniffi.bae_bridge_sync.BridgeTransferBatch

private const val FULL_DISK_CAUSE = "No space left on device (os error 28)"

/** The person's interactions with the Activity sheet, in the app's own activity over a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class ActivitySheetInteractionTest : InteractionOnFake() {
    @Test
    fun metadataThatWaitsKeepsTheOpenSheetAndItsButton() {
        openLibrary()
        deliverMetadata(wait = null)
        compose.onNodeWithContentDescription("Activity").performClick()
        compose.waitForText("Downloading metadata")
        compose.onNodeWithText("3 of 12 people").assertExists()
        assertEquals(false, checkNotNull(ring()).isTurning)

        deliverMetadata(wait = BridgeMetadataWait.MusicBrainzBusy)
        compose.waitForText("MusicBrainz is busy")
        // With no problem listed, a button with no ring shows the pause symbol.
        compose.onNodeWithContentDescription("Activity").assertExists()
        assertNull(ring())

        perform(
            Interaction.CLOSE_ACTIVITY_WHILE_METADATA_WAITS,
            action = { compose.onNodeWithContentDescription("Drag handle").performClick() },
            shows = { compose.waitUntilGone(hasContentDescription("Activity")) },
        )
    }

    /** The Activity button's ring, while it shows one. */
    private fun ring(): AndroidProgressRingView? {
        val content = compose.activity.window.decorView
        return generateSequence(listOf(content)) { level ->
            level.flatMap { (it as? ViewGroup)?.children?.toList() ?: emptyList() }.ifEmpty { null }
        }.flatten().filterIsInstance<AndroidProgressRingView>().singleOrNull()
    }

    /** Core's word while it downloads metadata, or while the downloads wait for [wait]: the indicator and the line. */
    private fun deliverMetadata(wait: BridgeMetadataWait?) {
        handle.syncIndicator.deliver(
            BridgeSyncIndicator(
                ring = BridgeActivityRing.Fills(BridgeRingLine.DOWNLOADING_METADATA).takeIf { wait == null },
                held = false,
                metadataWaiting = wait != null,
                failure = null,
                fullDisk = null,
            ),
        )
        handle.metadataLine.deliver(BridgeMetadataActivity(BridgeTransferBatch(done = 3u, total = 12u), share = 0.25, wait = wait))
        compose.waitForIdle()
    }

    @Test
    fun aFullDiskOpensItsLineAndCauses() {
        openLibrary()
        handle.syncIndicator.deliver(
            BridgeSyncIndicator(
                ring = null,
                held = false,
                metadataWaiting = false,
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
