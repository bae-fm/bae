package fm.bae.app.shots

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.padding
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.BaeTheme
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

    @Test
    fun androidComponentProgressRingOnTheStage() =
        component("android.component.progress-ring.on-the-stage") {
            Box(Modifier.background(BaeTheme.colors.backdrop).padding(8.dp)) {
                AndroidProgressRing(RingShare.Fixed(0.4), onStage = true)
            }
        }
}
