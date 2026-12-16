package fm.bae.app.core

import androidx.activity.ComponentDialog
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowDialog
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeJoinRequest
import uniffi.bae_bridge_settings.BridgeJoinRequestInfo
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.NoHandle

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class JoinRequestInteractionTest : SettingsInteraction() {
    private val request =
        object : BridgeJoinRequest(NoHandle) {
            override fun info() =
                BridgeJoinRequestInfo(
                    invite = "pending-invite",
                    member = "joining-member",
                    deviceName = "Joining phone",
                    name = "Ari",
                    confirmation = "041 778",
                )
        }

    @Test
    fun approveLetsThePersonIn() {
        openTheRequest()

        val counter = compose.counting { compose.clickText("Approve") }

        compose.onNodeWithText(TITLE).assertDoesNotExist()
        compose.onNodeWithText("No name yet").assertExists()
        compose.onNodeWithText("Dismiss").assertExists()
        assertEquals(listOf(SettingsCall.ApproveJoin(request)), settings.calls)
        assertWithinBudget(Interaction.APPROVE_JOIN_REQUEST, counter)
    }

    @Test
    fun declineEndsTheInvite() {
        openTheRequest()

        val counter = compose.counting { compose.clickText("Decline") }

        compose.onNodeWithText(TITLE).assertDoesNotExist()
        compose.onNodeWithText(INVITE_LABEL).assertDoesNotExist()
        assertEquals(listOf(SettingsCall.DeclineJoin(request)), settings.calls)
        assertWithinBudget(Interaction.DECLINE_JOIN_REQUEST, counter)
    }

    @Test
    fun backClosesTheRequestAndKeepsIt() {
        openTheRequest()

        val counter = compose.counting { closeTheDialog() }

        compose.onNodeWithText(TITLE).assertDoesNotExist()
        compose.onNodeWithText(INVITE_LABEL).assertIsDisplayed()
        assertEquals(listOf(request.info().invite), settings.waitingRequests.last().first)
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.CLOSE_JOIN_REQUEST, counter)
    }

    @Test
    fun theInvitesRowOpensTheRequestAgain() {
        openTheRequest()
        closeTheDialog()
        compose.waitForIdle()
        val previousReads = settings.waitingRequests.size

        val counter = compose.counting { compose.clickText(INVITE_LABEL) }

        compose.onNodeWithText(TITLE).assertIsDisplayed()
        assertEquals(listOf(emptyList<String>()), settings.waitingRequests.drop(previousReads).map { it.first })
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.REOPEN_JOIN_REQUEST, counter)
    }

    private fun openTheRequest() {
        settings.giveInvite(
            BridgeInvite(
                id = request.info().invite,
                member = request.info().member,
                label = INVITE_LABEL,
                labelInitials = "AK",
                access = BridgeMemberAccess.S3AccessKey(INVITE_LABEL),
                shown = BridgeInviteShown.Code("CVI1 TEST", BridgeInviteProgress.Deciding(request)),
                held = null,
            ),
        )
        compose.openPeople()
        compose.onNodeWithText(TITLE).assertIsDisplayed()
        compose.onNodeWithText(request.info().confirmation).assertIsDisplayed()
    }

    private fun closeTheDialog() {
        compose.runOnUiThread {
            (ShadowDialog.getLatestDialog() as ComponentDialog).onBackPressedDispatcher.onBackPressed()
        }
    }

    private companion object {
        const val INVITE_LABEL = "ari-key"
        const val TITLE = "Ari wants to join"
    }
}
