package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.lifecycle.Lifecycle
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.coreString
import fm.bae.app.playback.AudioFocus
import fm.bae.app.session.LibraryOpener
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

/** The app tells core each time it comes to the front, so that core looks again for the computer that keeps a library. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AppComesToFrontTest : InteractionOnFake() {
    private val host get() = (compose.activity.application as FakeCoreTestApp).startedHost

    /** The person leaves bae and comes back to it. */
    private fun leaveAndComeBack() {
        compose.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
        compose.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)
        compose.waitForIdle()
    }

    @Test
    fun coreHearsItWithALibraryOpen() {
        openLibrary()
        assertEquals("the launch", 1, host.timesInFront)

        leaveAndComeBack()

        assertEquals("the launch and the return", 2, host.timesInFront)
    }

    @Test
    @Config(application = WelcomeFakeApp::class)
    fun coreHearsItWhileAJoinRunsWithNoLibraryOpen() {
        settleLaunch()
        compose.reachJoinName()
        compose.typeJoinName()
        compose.clickText("Join")
        compose.requireShown("Waiting for $INVITER to let you in…")
        assertEquals("the launch", 1, host.timesInFront)

        leaveAndComeBack()

        assertEquals("the launch and the return", 2, host.timesInFront)
        compose.requireShown("Waiting for $INVITER to let you in…")
    }
}

/** A launch that failed has no host to tell, and shows why it failed whenever the person comes back to it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FailedLaunchFakeApp::class, qualifiers = "w411dp-h914dp")
class FailedLaunchComesToFrontTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theStartupErrorStays() {
        val app = compose.activity.application as FailedLaunchFakeApp
        assertNotNull(app.startupError)
        val title = compose.activity.coreString("ui.load_error.startup.title")
        compose.onNodeWithText(title).assertIsDisplayed()

        compose.activityRule.scenario.moveToState(Lifecycle.State.CREATED)
        compose.activityRule.scenario.moveToState(Lifecycle.State.RESUMED)

        compose.onNodeWithText(title).assertIsDisplayed()
    }
}

/** An app whose launch fails as it makes the host. */
class FailedLaunchFakeApp : FakeCoreTestApp() {
    override fun openLibraries(
        diagnostics: BridgeDiagnostics,
        audioFocus: AudioFocus,
    ): LibraryOpener = throw BridgeException.Diagnostic(BridgeErrorCategory.Config, "no folder for the libraries")
}
