package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with inviting a person: the form, the invite's dialog and the invite's row, in the app's own activity. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class InviteInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    /** Opens the invite form, and takes the S3 key of this device, which needs no typing. */
    private fun openFormWithOwnKey() {
        compose.openPeople()
        compose.clickText("Invite")
        compose.clickText("Use my key instead")
    }

    /** Creates an invite with this device's own key and waits until its dialog shows the code. */
    private fun createInvite() {
        openFormWithOwnKey()
        compose.clickText("Create invite")
        compose.waitForText("Scan or enter the code on their device.")
    }

    @Test
    fun cancelClosesTheInviteForm() {
        compose.openPeople()
        compose.clickText("Invite")

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Invite a person").assertDoesNotExist()
        assertWithinBudget(Interaction.CANCEL_INVITE_FORM, counter)
    }

    @Test
    fun aRoleSetsTheRoleTheInvitedPersonJoinsIn() {
        compose.openPeople()
        compose.clickText("Invite")

        val counter =
            compose.counting {
                compose.onNode(hasText("Admin") and isSelectable()).performClick()
            }

        compose.onNode(hasText("Admin") and isSelectable()).assertIsSelected()
        assertWithinBudget(Interaction.SET_INVITE_ROLE, counter)
    }

    @Test
    fun aLengthSetsHowLongTheInviteStaysOpen() {
        compose.openPeople()
        compose.clickText("Invite")

        val counter = compose.counting { compose.clickText("30 days") }

        compose.onNode(hasText("30 days") and isSelectable()).assertIsSelected()
        assertWithinBudget(Interaction.SET_INVITE_LIFETIME, counter)
    }

    @Test
    fun useMyKeyInsteadSaysTheInvitedPersonUsesThisDevicesKey() {
        compose.openPeople()
        compose.clickText("Invite")

        val counter = compose.counting { compose.clickText("Use my key instead") }

        compose.onNodeWithText("Use their own key instead").assertIsDisplayed()
        assertWithinBudget(Interaction.USE_OWN_INVITE_KEY, counter)
    }

    @Test
    fun createInviteShowsTheCodeToScan() {
        openFormWithOwnKey()

        val counter =
            compose.counting {
                compose.clickText("Create invite")
                compose.waitForText("Scan or enter the code on their device.")
            }

        compose.onNodeWithText("Scan or enter the code on their device.").assertIsDisplayed()
        compose.onNodeWithText("Cancel invite").assertIsDisplayed()
        assertWithinBudget(Interaction.CREATE_INVITE, counter)
    }

    @Test
    fun doneLeavesTheInvitesRowOnPeople() {
        createInvite()

        val counter = compose.counting { compose.clickText("Done") }

        compose.onNodeWithText("Invited").assertIsDisplayed()
        assertWithinBudget(Interaction.CLOSE_INVITE, counter)
    }

    @Test
    fun theInvitesRowShowsItsDialogAgain() {
        createInvite()
        compose.clickText("Done")

        val counter = compose.counting { compose.clickText("Invited") }

        compose.onNodeWithText("Scan or enter the code on their device.").assertIsDisplayed()
        assertWithinBudget(Interaction.REOPEN_INVITE, counter)
    }

    @Test
    fun cancelInviteAsksBeforeItEndsTheInvite() {
        createInvite()

        val counter = compose.counting { compose.clickText("Cancel invite") }

        compose.onNodeWithText("will not be able to use this invite.", substring = true).assertIsDisplayed()
        assertWithinBudget(Interaction.ASK_TO_CANCEL_INVITE, counter)
    }

    @Test
    fun confirmingTakesTheInvitesRowFromPeople() {
        createInvite()
        compose.clickText("Cancel invite")
        compose.waitForText("Keep")

        val counter =
            compose.counting {
                compose.onAllNodesWithText("Cancel invite").onLast().performClick()
                compose.waitUntilShows(hasText("Invited").not())
            }

        compose.onNodeWithText("Invited").assertDoesNotExist()
        assertWithinBudget(Interaction.CONFIRM_INVITE_CANCEL, counter)
    }
}
