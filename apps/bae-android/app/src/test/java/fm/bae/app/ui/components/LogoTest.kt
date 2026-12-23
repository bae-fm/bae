package fm.bae.app.ui.components

import android.app.Application
import android.os.Looper
import android.provider.Settings
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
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
        assertEquals("the logo holds still, as the still logo does", 0, pieces().size)

        setTestAnimatorScale(1f)
        hearTheChange()
        assertFloating("the sheep and the word float")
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
        assertEquals("the logo holds still", 0, pieces().size)

        setTestBatterySaver(context, false)
        hearTheChange()
        assertFloating("the logo floats")

        setTestBatterySaver(context, true)
        hearTheChange()
        assertEquals("the logo holds still again", 0, pieces().size)
    }

    @Test
    fun aStillLogoHasNoFloatingPieces() {
        setTestAnimatorScale(1f)
        compose.setContent { TestTheme { Logo(size = 120.dp, bob = false, glow = true) } }
        assertEquals(0, pieces().size)
    }

    @Test
    fun oneImageNamesTheStillSheepAndWord() {
        setTestAnimatorScale(0f)
        showLogo()
        assertOneImageNamesTheWholeMark()
    }

    @Test
    fun oneImageNamesTheFloatingSheepAndWord() {
        setTestAnimatorScale(1f)
        showLogo()
        hearTheChange()
        assertFloating("the sheep and the word float")
        assertOneImageNamesTheWholeMark()
    }

    /**
     * Fails unless one image named "bae" covers the sheep and the word, as on the board: the sheep's 120 dp wide, and
     * as tall as the sheep's 112, the gap's 7 and the word's 29 together.
     */
    private fun assertOneImageNamesTheWholeMark() {
        compose
            .onNodeWithContentDescription("bae")
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.Image))
            .assertWidthIsEqualTo(120.dp)
            .assertHeightIsEqualTo(148.dp)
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
        compose.mainClock.advanceTimeByFrame()
    }

    /** Fails unless the sheep and the word each have a floating piece that loops. */
    private fun assertFloating(message: String) {
        val pieces = pieces()
        assertEquals("the sheep and the word", 2, pieces.size)
        assertTrue(message, pieces.all { it.isLooping })
    }

    /** The logo's floating pieces, the views that draw the sheep and the word while the logo floats. */
    private fun pieces(): List<LoopingVectorView> = compose.runOnIdle { loopingViews(compose.activity.findViewById(android.R.id.content)) }
}
