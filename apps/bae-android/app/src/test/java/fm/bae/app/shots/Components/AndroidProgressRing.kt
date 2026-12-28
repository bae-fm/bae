package fm.bae.app.shots

import fm.bae.app.ui.components.AndroidProgressRing
import fm.bae.app.ui.components.RingShare
import org.junit.Test

/** The component shots of `AndroidProgressRing`, one for each row of its preview. */
class AndroidProgressRingShots : BaeBoardShot() {
    @Test
    fun androidComponentProgressRingProgress() =
        component("android.component.progress-ring.progress") { AndroidProgressRing(RingShare.Fixed(0.4)) }

    @Test
    fun androidComponentProgressRingTurning() =
        component("android.component.progress-ring.turning") { AndroidProgressRing(RingShare.Turning) }
}
