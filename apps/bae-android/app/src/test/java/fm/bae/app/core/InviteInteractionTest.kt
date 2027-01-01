package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onLast
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.displayError
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.fakecore.SettingsLibrary
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_settings.BridgeInviteLifetime
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePendingReason
import uniffi.bae_bridge_shared.BridgePendingWait
import java.time.Instant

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

    @Test
    fun aHeldInvitesDetailsOpensTheErrorBehindItsReason() {
        val cause = "the fixture's storage refused the request"
        val held = BridgePendingWait(BridgePendingReason("core.pending.reason.storage", cause, emptyList()))
        settings.giveInvite(ariInvite(shown = BridgeInviteShown.Granting, held = held))
        compose.openPeople()
        compose.clickText("ari-key")
        compose.onNodeWithText("Cancel invite").assertIsDisplayed()
        compose.onNodeWithText(cause, substring = true).assertDoesNotExist()

        perform(Interaction.SHOW_HELD_INVITE_DETAILS, { compose.clickText("Details") }) {
            compose.onNodeWithText(cause, substring = true).assertExists()
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    private fun ariInvite(
        shown: BridgeInviteShown = BridgeInviteShown.Code("CVI1 TEST", BridgeInviteProgress.Waiting),
        held: BridgePendingWait? = null,
    ) = BridgeInvite(
        id = SettingsLibrary.INVITE_ID,
        member = "member-held",
        label = "ari-key",
        labelInitials = "AK",
        role = BridgeMemberRole.MEMBER,
        madeAt = Instant.EPOCH,
        endsAt = Instant.EPOCH,
        access = BridgeMemberAccess.S3AccessKey("ari-key"),
        shown = shown,
        held = held,
    )

    private val busy = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseBusy, "database is busy")

    /** The line the app shows for [busy]. */
    private val busyLine get() = checkNotNull(compose.activity.displayError(busy)).line

    private fun assertDialogSaysWhy() {
        compose.onNode(hasText("Invite") and hasAnyAncestor(isDialog())).assertIsDisplayed()
        compose.onAllNodesWithText(busyLine).assertCountEquals(1)
        compose.onNodeWithText("Done").assertIsDisplayed()
        compose.onNodeWithText("Cancel invite").assertDoesNotExist()
        compose.onNodeWithText("Scan or enter the code on their device.").assertDoesNotExist()
    }

    @Test
    fun anInviteThatCannotBeReadSaysWhy() {
        settings.giveInvite(ariInvite())
        settings.failInviteReads(busy)
        compose.openPeople()

        val counter =
            compose.counting {
                compose.clickText("ari-key")
                compose.waitForText(busyLine)
            }

        assertDialogSaysWhy()
        assertWithinBudget(Interaction.OPEN_UNREAD_INVITE, counter)
    }

    @Test
    fun anInviteReadAfterAFailureShowsItsCode() {
        settings.giveInvite(ariInvite())
        settings.failInviteReads(busy)
        compose.openPeople()
        compose.clickText("ari-key")
        compose.waitForText(busyLine)

        settings.giveInvite(ariInvite())
        compose.waitForText("Scan or enter the code on their device.")

        compose.onNodeWithText("Cancel invite").assertIsDisplayed()
        compose.onNodeWithText(busyLine).assertDoesNotExist()
    }

    @Test
    fun aReadThatFailsReplacesTheOpenCode() {
        settings.giveInvite(ariInvite())
        compose.openPeople()
        compose.clickText("ari-key")
        compose.waitForText("Scan or enter the code on their device.")

        settings.failInviteReads(busy)
        compose.waitForText(busyLine)

        assertDialogSaysWhy()
    }
}
