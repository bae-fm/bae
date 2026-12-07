package fm.bae.app.ui.components

import android.app.Application
import android.os.Looper
import android.provider.Settings
import android.view.View
import android.view.ViewGroup
import androidx.activity.ComponentActivity
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.unit.dp
import builds.shots.setTestAnimatorScale
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.setTestBatterySaver
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class LogoTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun theVisibleLogoStartsFloatingWhenAndroidEnablesAnimations() {
        setTestAnimatorScale(0f)
        showLogo()
        assertEquals("the sheep and the word", 2, pieces().size)
        assertTrue("the logo rests", pieces().none { it.isLooping })

        setTestAnimatorScale(1f)
        hearTheChange()
        assertTrue("the sheep and the word float", pieces().all { it.isLooping })
        assertNoFrameAsked()
    }

    @Test
    @Config(sdk = [32], application = Application::class)
    fun theVisibleLogoPausesAndResumesWithBatterySaver() {
        val context = compose.activity
        Settings.Global.putFloat(context.contentResolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f)
        setTestAnimatorScale(1f)
        setTestBatterySaver(context, true)
        showLogo()
        assertTrue("the logo rests", pieces().none { it.isLooping })

        setTestBatterySaver(context, false)
        hearTheChange()
        assertTrue("the logo floats", pieces().all { it.isLooping })

        setTestBatterySaver(context, true)
        hearTheChange()
        assertTrue("the logo rests again", pieces().none { it.isLooping })
    }

    @Test
    fun aStillLogoHasNoFloatingPieces() {
        setTestAnimatorScale(1f)
        compose.setContent { TestTheme { Logo(size = 120.dp, bob = false, glow = true) } }
        assertEquals(0, pieces().size)
    }

    private fun showLogo() {
        compose.mainClock.autoAdvance = false
        compose.setContent {
            TestTheme { Logo(size = 120.dp, bob = true, glow = true) }
        }
    }

    /**
     * Delivers the change to the logo, which writes it outside a composition. The compose runtime hears of such a write
     * only once it is told, and after some other test classes in the same process, nothing else tells it.
     */
    private fun hearTheChange() {
        shadowOf(Looper.getMainLooper()).idle()
        Snapshot.sendApplyNotifications()
    }

    /** The logo's floating pieces, the views that draw the sheep and the word while the logo floats. */
    private fun pieces(): List<LoopingVectorView> =
        compose.runOnIdle { views(compose.activity.findViewById(android.R.id.content)).filterIsInstance<LoopingVectorView>() }

    private fun views(view: View): List<View> =
        listOf(view) +
            ((view as? ViewGroup)?.let { group -> (0 until group.childCount).flatMap { views(group.getChildAt(it)) } } ?: emptyList())
}
