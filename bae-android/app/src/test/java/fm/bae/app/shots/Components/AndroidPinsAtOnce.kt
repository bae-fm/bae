package fm.bae.app.shots

import androidx.compose.runtime.mutableStateOf
import fm.bae.app.ui.downloads.AndroidPinsAtOnce
import org.junit.Test

/** The component shots of `AndroidPinsAtOnce`, one for each row of its preview. */
class AndroidPinsAtOnceShots : BaeBoardShot() {
    @Test
    fun androidComponentPinsAtOnceThreeAtOnce() =
        component("android.component.pins-at-once.three-at-once") {
            AndroidPinsAtOnce(value = mutableStateOf(3u), limit = mutableStateOf(6u), onSelect = {})
        }

    @Test
    fun androidComponentPinsAtOnceOneOfFour() =
        component("android.component.pins-at-once.one-of-four") {
            AndroidPinsAtOnce(value = mutableStateOf(1u), limit = mutableStateOf(4u), onSelect = {})
        }
}
