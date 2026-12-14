package fm.bae.app.core

import androidx.activity.ComponentDialog
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowDialog

/** Each interaction with the dialog that asks to let a second person in, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class JoinRequestInteractionTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private lateinit var device: JoiningDevice

    @Test
    fun approveLetsThePersonIn() {
        openTheRequest()

        val counter =
            compose.counting {
                compose.clickText("Approve")
                compose.waitUntilShows(hasText("Dismiss"))
                compose.awaitSync()
            }

        compose.onNodeWithText(TITLE).assertDoesNotExist()
        // Their profile arrives once their device opens the library, so the row has no name yet.
        compose.onNodeWithText("No name yet").assertExists()
        assertWithinBudget(Interaction.APPROVE_JOIN_REQUEST, counter)
    }

    @Test
    fun declineEndsTheInvite() {
        openTheRequest()

        val counter =
            compose.counting {
                compose.clickText("Decline")
                compose.waitUntilGone(hasText(TEST_ACCESS_KEY))
                compose.awaitSync()
            }

        compose.onNodeWithText(TITLE).assertDoesNotExist()
        compose.onNodeWithText(TEST_ACCESS_KEY).assertDoesNotExist()
        assertWithinBudget(Interaction.DECLINE_JOIN_REQUEST, counter)
    }

    @Test
    fun backClosesTheRequestAndKeepsIt() {
        openTheRequest()

        val counter = compose.counting { closeTheDialog() }

        compose.onNodeWithText(TITLE).assertDoesNotExist()
        compose.onNodeWithText(TEST_ACCESS_KEY).assertIsDisplayed()
        assertWithinBudget(Interaction.CLOSE_JOIN_REQUEST, counter)
    }

    @Test
    fun theInvitesRowOpensTheRequestAgain() {
        openTheRequest()
        closeTheDialog()
        compose.waitForIdle()

        val counter =
            compose.counting {
                compose.clickText(TEST_ACCESS_KEY)
                compose.waitUntilShows(hasText(TITLE))
            }

        compose.onNodeWithText(TITLE).assertIsDisplayed()
        assertWithinBudget(Interaction.REOPEN_JOIN_REQUEST, counter)
    }

    /**
     * Opens People and devices, where a second person's request to join comes to show. Their device then stops waiting
     * for the answer, so it takes no step of its own while the test counts.
     */
    private fun openTheRequest() {
        compose.openPeople()
        val app = compose.activity.application as BaeTestApp
        device = JoiningDevice(app.diagnostics, folder.newFolder("joining-home"), app.dropboxTokenServer)
        device.stopWaiting(askToJoin(device))
        syncNow()
        compose.waitUntilShows(hasText(TITLE))
        compose.awaitSync()
    }

    private fun closeTheDialog() {
        compose.runOnUiThread {
            (ShadowDialog.getLatestDialog() as ComponentDialog).onBackPressedDispatcher.onBackPressed()
        }
    }

    @After
    fun closeTheSecondDevice() = device.close()

    private companion object {
        const val TITLE = "$SECOND_PERSON wants to join"
    }
}
