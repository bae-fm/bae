package fm.bae.app.ui.playback

import android.app.Application
import android.view.MotionEvent
import android.view.View
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.receiverWithoutVolume
import fm.bae.app.ui.TestTheme
import kotlinx.coroutines.CompletableDeferred
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeRemotePlayback
import uniffi.bae_bridge_playback.BridgeRendererKind

/** The volume row: mute and the slider, which shows a dragged level until the call that sets it returns, or for a receiver that takes no volume from bae, a line saying where it is set. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidVolumeRowTest {
    @get:Rule
    val compose = createComposeRule()

    private fun receiver(takesVolume: Boolean) =
        BridgeCastReceiver(
            id = "den",
            name = "Den",
            kind = BridgeRendererKind.DLNA,
            model = null,
            address = "192.168.1.57",
            takesVolume = takesVolume,
        )

    private fun show(receiverWithoutVolume: String?) {
        compose.setContent {
            TestTheme {
                AndroidVolumeRow(0.7f, false, {}, {}, {}, {}, receiverWithoutVolume)
            }
        }
    }

    @Test
    fun aReceiverWithoutVolumeGetsALineInPlaceOfMuteAndTheSlider() {
        show(receiverWithoutVolume(BridgeRemotePlayback.On(receiver(takesVolume = false))))

        compose.onNodeWithText("Volume is set on Den").assertIsDisplayed()
        compose.onAllNodesWithContentDescription("Mute").assertCountEquals(0)
    }

    @Test
    fun otherPlaybackKeepsMuteAndTheSlider() {
        assertEquals(null, receiverWithoutVolume(BridgeRemotePlayback.On(receiver(takesVolume = true))))
        assertEquals(null, receiverWithoutVolume(BridgeRemotePlayback.Local))
        show(null)

        compose.onNodeWithContentDescription("Mute").assertIsDisplayed()
        compose.onAllNodesWithText("Volume is set on Den").assertCountEquals(0)
    }

    /** The slider shows the level a drag ended on until the call that sets it returns, then the stored level. */
    @Test
    fun aDraggedLevelStaysUntilItsSetReturns() {
        val stored = CompletableDeferred<Unit>()
        val sets = mutableListOf<Float>()
        lateinit var root: View
        compose.setContent {
            root = LocalView.current
            TestTheme {
                AndroidVolumeRow(0.7f, false, {}, {}, {}, { level ->
                    sets.add(level)
                    stored.await()
                })
            }
        }
        compose.waitForIdle()
        val line = only<SeekLineView>(root)

        compose.runOnUiThread {
            line.touch(MotionEvent.ACTION_DOWN, 0.3)
            line.touch(MotionEvent.ACTION_UP, 0.3)
        }
        compose.waitForIdle()
        assertEquals(listOf(0.3f), sets.map { Math.round(it * 100) / 100f })
        assertEquals("the dragged level shows until the call that sets it returns", 0.3, line.fraction, 0.01)

        stored.complete(Unit)
        compose.waitForIdle()
        assertEquals("the stored level shows once the call that sets it returns", 0.7, line.fraction, 0.01)
    }

    /** A touch that the system takes over drops no level: it sets none, and the slider shows the stored one. */
    @Test
    fun aCancelledDragSetsNoLevel() {
        val calls = mutableListOf<String>()
        lateinit var root: View
        compose.setContent {
            root = LocalView.current
            TestTheme {
                AndroidVolumeRow(0.7f, true, {}, { calls.add("drag") }, { calls.add("cancel") }, { calls.add("set") })
            }
        }
        compose.waitForIdle()
        val line = only<SeekLineView>(root)

        compose.runOnUiThread {
            line.touch(MotionEvent.ACTION_DOWN, 0.3)
            line.touch(MotionEvent.ACTION_CANCEL, 0.3)
        }
        compose.waitForIdle()
        assertEquals(listOf("drag", "cancel"), calls)
        assertEquals(0.7, line.fraction, 0.01)
    }

    /** A receiver that takes no volume puts its line in the slider's place, which ends a drag under way. */
    @Test
    fun aDragEndsWhenAReceiverTakesTheVolume() {
        val calls = mutableListOf<String>()
        var receiver by mutableStateOf<String?>(null)
        lateinit var root: View
        compose.setContent {
            root = LocalView.current
            TestTheme {
                AndroidVolumeRow(
                    0.7f,
                    false,
                    {},
                    { calls.add("drag") },
                    { calls.add("cancel") },
                    { calls.add("set") },
                    receiver,
                )
            }
        }
        compose.waitForIdle()
        val line = only<SeekLineView>(root)

        compose.runOnUiThread { line.touch(MotionEvent.ACTION_DOWN, 0.3) }
        receiver = "Den"
        compose.waitForIdle()
        assertEquals(listOf("drag", "cancel"), calls)
    }
}
