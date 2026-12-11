package fm.bae.app.playback

import android.os.Looper
import androidx.media3.common.Player
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.plainCreditText
import fm.bae.app.session.PlaybackService
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeRepeatMode

/**
 * The repeat-mode mapping in both directions. Core reports its mode as a
 * [BridgeRepeatMode]; the player mirrors it into the Media3 [Player] repeat mode
 * (for the system controls) and the in-app [BaeCorePlayer.repeatMode] flow.
 * A user toggling the system control drives the reverse: the Media3 repeat mode
 * maps back to a [BridgeRepeatMode] the player forwards to core.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class RepeatModeMappingTest {
    @Test
    fun coreModeMapsToMedia3AndInAppFlow() {
        val player = player()

        val cases =
            listOf(
                BridgeRepeatMode.OFF to Player.REPEAT_MODE_OFF,
                BridgeRepeatMode.TRACK to Player.REPEAT_MODE_ONE,
                BridgeRepeatMode.CONTEXT to Player.REPEAT_MODE_ALL,
            )
        for ((coreMode, media3Mode) in cases) {
            player.onQueueStatus(queueStatus(repeatMode = coreMode))
            shadowOf(Looper.getMainLooper()).idle()

            assertEquals(coreMode, player.repeatMode.value)
            assertEquals(media3Mode, (player as Player).repeatMode)
        }
    }

    @Test
    fun userMedia3ModeMapsBackToCoreMode() {
        val (player, handle) = playerWithRecorder()

        val cases =
            listOf(
                Player.REPEAT_MODE_OFF to BridgeRepeatMode.OFF,
                Player.REPEAT_MODE_ONE to BridgeRepeatMode.TRACK,
                Player.REPEAT_MODE_ALL to BridgeRepeatMode.CONTEXT,
            )
        for ((media3Mode, coreMode) in cases) {
            handle.repeatModes.clear()
            (player as Player).repeatMode = media3Mode
            shadowOf(Looper.getMainLooper()).idle()

            assertEquals(coreMode, handle.repeatModes.single())
        }
    }

    private fun player(): BaeCorePlayer = player(FakeAppHandle())

    private fun playerWithRecorder(): Pair<BaeCorePlayer, RepeatModeRecordingHandle> {
        val handle = RepeatModeRecordingHandle()
        return player(handle) to handle
    }

    private fun player(handle: AppHandleInterface): BaeCorePlayer =
        BaeCorePlayer(
            applicationLooper = Looper.getMainLooper(),
            appHandle = handle,
            system =
                PlaybackSystem(
                    RuntimeEnvironment.getApplication(),
                    AudioFocus(
                        RuntimeEnvironment.getApplication(),
                    ),
                    PlaybackService::class.java,
                    {
                        false
                    },
                ),
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            creditLineText = ::plainCreditText,
        )

    private class RepeatModeRecordingHandle : FakeAppHandle() {
        val repeatModes = mutableListOf<BridgeRepeatMode>()

        override suspend fun setRepeatMode(mode: BridgeRepeatMode) {
            repeatModes += mode
        }
    }
}
