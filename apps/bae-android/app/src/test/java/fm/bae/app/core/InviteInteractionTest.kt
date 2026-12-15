package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeInviteLifetime
import uniffi.bae_bridge_settings.BridgeMemberRole

/** Each interaction with inviting a person: the form, the invite's dialog and the invite's row, in the app's own activity. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class InviteInteractionTest : SettingsInteraction() {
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
        assertEquals(
            listOf(SettingsCall.Invite(BridgeMemberRole.MEMBER, BridgeInviteAccess.HeldS3AccessKey, BridgeInviteLifetime.SEVEN_DAYS)),
            settings.calls,
        )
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
                compose.waitUntilGone(hasText("Invited"))
            }

        compose.onNodeWithText("Invited").assertDoesNotExist()
        assertEquals(SettingsCall.CancelInvite(SettingsLibrary.INVITE_ID), settings.calls.last())
        assertWithinBudget(Interaction.CONFIRM_INVITE_CANCEL, counter)
    }
}
