package fm.bae.app.shots

import fm.bae.app.ui.playback.AndroidPlayPause
import fm.bae.app.ui.playback.PlayPauseSize
import org.junit.Test

/** The component shots of `AndroidPlayPause`, one for each row of its preview. */
class AndroidPlayPauseShots : BaeBoardShot() {
    @Test
    fun androidComponentPlayPausePaused() =
        component("android.component.play-pause.paused") { AndroidPlayPause(false, PlayPauseSize.BAR, false) {} }

    @Test
    fun androidComponentPlayPausePlaying() =
        component("android.component.play-pause.playing") { AndroidPlayPause(true, PlayPauseSize.BAR, false) {} }

    @Test
    fun androidComponentPlayPauseWaiting() =
        component("android.component.play-pause.waiting") { AndroidPlayPause(true, PlayPauseSize.BAR, waiting.waitsOnStorage) {} }

    @Test
    fun androidComponentPlayPauseFullPlayer() =
        component("android.component.play-pause.full-player") { AndroidPlayPause(true, PlayPauseSize.FULL, false) {} }
}
