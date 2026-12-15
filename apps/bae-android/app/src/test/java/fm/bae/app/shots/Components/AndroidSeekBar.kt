package fm.bae.app.shots

import fm.bae.app.ui.playback.SeekLineLook
import org.junit.Test
import uniffi.bae_bridge_playback.BridgeTrackSpan

/** The component shots of `AndroidSeekBar`, one for each row of its preview. */
class AndroidSeekBarShots : BaeBoardShot() {
    @Test
    fun androidComponentSeekBarPlaying() = component("android.component.seek-bar.playing") { playing.SeekRow() }

    @Test
    fun androidComponentSeekBarHoles() = component("android.component.seek-bar.holes") { holes.SeekRow() }

    @Test
    fun androidComponentSeekBarLarge() = component("android.component.seek-bar.large") { playing.SeekRow(SeekLineLook.LARGE) }
}

private val holes =
    PlayerStaging(
        elapsedSeconds = 61,
        held = listOf(BridgeTrackSpan(0.0, 0.3), BridgeTrackSpan(0.55, 0.7)),
    )
