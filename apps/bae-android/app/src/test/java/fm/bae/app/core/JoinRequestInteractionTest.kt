package fm.bae.app.core

import androidx.activity.ComponentDialog
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.window.DialogWindowProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeJoinRequest
import uniffi.bae_bridge_settings.BridgeJoinRequestInfo
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.NoHandle
import java.time.Instant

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

        perform(Interaction.APPROVE_JOIN_REQUEST, action = { compose.clickText("Approve") }) {
            compose.onNodeWithText(TITLE).assertDoesNotExist()
            compose.onNodeWithText("No name yet").assertExists()
            compose.onNodeWithText("Dismiss").assertExists()
            assertEquals(listOf(SettingsCall.ApproveJoin(request)), settings.calls)
        }
    }

    @Test
    fun declineEndsTheInvite() {
        openTheRequest()

        perform(Interaction.DECLINE_JOIN_REQUEST, action = { compose.clickText("Decline") }) {
            compose.onNodeWithText(TITLE).assertDoesNotExist()
            compose.onNodeWithText(INVITE_LABEL).assertDoesNotExist()
            assertEquals(listOf(SettingsCall.DeclineJoin(request)), settings.calls)
        }
    }

    @Test
    fun backClosesTheRequestAndKeepsIt() {
        openTheRequest()

        perform(Interaction.CLOSE_JOIN_REQUEST, action = { closeTheDialog() }) {
            compose.onNodeWithText(TITLE).assertDoesNotExist()
            compose.onNodeWithText(INVITE_LABEL).assertExists()
            assertEquals(listOf(request.info().invite), settings.waitingRequests.last().first)
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    @Test
    fun theInvitesRowOpensTheRequestAgain() {
        openTheRequest()
        closeTheDialog()
        compose.waitForIdle()
        val previousReads = settings.waitingRequests.size

        perform(Interaction.REOPEN_JOIN_REQUEST, action = { compose.clickText(INVITE_LABEL) }) {
            compose.onNodeWithText(TITLE).assertExists()
            assertEquals(listOf(emptyList<String>()), settings.waitingRequests.drop(previousReads).map { it.first })
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    private fun openTheRequest() {
        settings.giveInvite(
            BridgeInvite(
                id = request.info().invite,
                member = request.info().member,
                label = INVITE_LABEL,
                labelInitials = "AK",
                role = BridgeMemberRole.MEMBER,
                madeAt = Instant.EPOCH,
                endsAt = Instant.EPOCH,
                access = BridgeMemberAccess.S3AccessKey(INVITE_LABEL),
                shown = BridgeInviteShown.Code("CVI1 TEST", BridgeInviteProgress.Deciding(request)),
                held = null,
            ),
        )
        compose.openPeople()
        compose.onNodeWithText(TITLE).assertExists()
        compose.onNodeWithText(request.info().confirmation).assertExists()
    }

    private fun closeTheDialog() {
        val root = compose.onNodeWithText(TITLE).fetchSemanticsNode().root as ViewRootForTest
        compose.runOnUiThread {
            val window = (root.view.parent as DialogWindowProvider).window
            (window.callback as ComponentDialog).onBackPressedDispatcher.onBackPressed()
        }
    }

    private companion object {
        const val INVITE_LABEL = "ari-key"
        const val TITLE = "Ari wants to join"
    }
}
