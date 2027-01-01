package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.fakecore.otherMembership
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeHistorySharing
import uniffi.bae_bridge_settings.BridgeLibraryMember
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeProfile

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class MemberPageInteractionTest : SettingsInteraction() {
    @Test
    fun aPersonsRowOpensTheirPage() {
        settings.giveMember(otherMember())
        compose.openPeople()

        perform(Interaction.OPEN_MEMBER_PAGE, action = { compose.clickText(OTHER_PERSON) }) {
            compose.onNodeWithText("Remove from library").assertExists()
            compose.onNodeWithText("Make admin").assertExists()
            assertEquals(listOf(OTHER_MEMBER_ID), settings.persons.map { it.first })
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    @Test
    fun makeAdminMakesTheMemberAnAdmin() {
        openTheirPage(BridgeMemberRole.MEMBER)

        perform(Interaction.MAKE_ADMIN, action = { compose.clickText("Make admin") }) {
            compose.onNodeWithText("Make member").assertExists()
            compose.onNodeWithText("Dismiss").assertExists()
            assertEquals(listOf(SettingsCall.SetRole(OTHER_MEMBER_ID, BridgeMemberRole.ADMIN)), settings.calls)
        }
    }

    @Test
    fun makeMemberMakesTheAdminAMember() {
        openTheirPage(BridgeMemberRole.ADMIN)

        perform(Interaction.MAKE_MEMBER, action = { compose.clickText("Make member") }) {
            compose.onNodeWithText("Make admin").assertExists()
            compose.onNodeWithText("Dismiss").assertExists()
            assertEquals(listOf(SettingsCall.SetRole(OTHER_MEMBER_ID, BridgeMemberRole.MEMBER)), settings.calls)
        }
    }

    @Test
    fun dismissRemovesOnlyTheSelectedRoleChange() {
        openTheirPage()
        compose.clickText("Make admin")
        compose.clickText("Make member")

        val makeAdmin = "Make $OTHER_PERSON an admin"
        val makeMember = "Make $OTHER_PERSON a member"
        compose.onNodeWithText(makeAdmin).assertExists()
        compose.onNodeWithText(makeMember).assertExists()
        compose.onAllNodesWithText("Dismiss").assertCountEquals(2)
        assertEquals(
            listOf(
                SettingsCall.SetRole(OTHER_MEMBER_ID, BridgeMemberRole.ADMIN),
                SettingsCall.SetRole(OTHER_MEMBER_ID, BridgeMemberRole.MEMBER),
            ),
            settings.calls,
        )

        perform(Interaction.DISMISS_ADMIN_CHANGE, action = { compose.onAllNodesWithText("Dismiss")[0].performClick() }) {
            compose.onNodeWithText(makeAdmin).assertDoesNotExist()
            compose.onNodeWithText(makeMember).assertExists()
            compose.onNodeWithText("Make admin").assertExists()
        }
        perform(Interaction.DISMISS_ADMIN_CHANGE, action = { compose.clickText("Dismiss") }) {
            compose.onNodeWithText("Changes from this device").assertDoesNotExist()
            compose.onNodeWithText("Make admin").assertExists()
        }

        val (first, second) = settings.calls.drop(2).map { (it as SettingsCall.Acknowledge).operation }
        assertEquals(4, settings.calls.size)
        assertNotEquals(first, second)
    }

    @Test
    fun removeFromLibraryAsksFirst() {
        openTheirPage()

        perform(Interaction.ASK_TO_REMOVE_PERSON, action = { compose.clickText("Remove from library") }) {
            compose.onNodeWithText("Remove $OTHER_PERSON?").assertExists()
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    @Test
    fun cancelKeepsThePerson() {
        openTheirPage()
        compose.clickText("Remove from library")

        perform(Interaction.CANCEL_PERSON_REMOVAL, action = { compose.clickText("Cancel") }) {
            compose.onNodeWithText("Remove $OTHER_PERSON?").assertDoesNotExist()
            compose.onNodeWithText("Remove from library").assertExists()
            assertEquals(emptyList<SettingsCall>(), settings.calls)
        }
    }

    @Test
    fun removeRemovesThePersonAndReturnsToPeople() {
        openTheirPage()
        compose.clickText("Remove from library")

        perform(Interaction.CONFIRM_PERSON_REMOVAL, action = { compose.clickText("Remove") }) {
            compose.onNodeWithText(OTHER_PERSON).assertDoesNotExist()
            compose.onNodeWithText("Remove $OTHER_PERSON").assertExists()
            compose.onNodeWithText("You").assertExists()
            assertEquals(listOf(SettingsCall.RemoveMember(OTHER_MEMBER_ID)), settings.calls)
        }
    }

    private fun openTheirPage(role: BridgeMemberRole = BridgeMemberRole.MEMBER) {
        settings.giveMember(otherMember(role))
        compose.openPeople()
        compose.clickText(OTHER_PERSON)
        compose.onNodeWithText("Remove from library").assertExists()
    }
}

internal const val OTHER_PERSON = "Second Person"
private const val OTHER_MEMBER_ID = "other-member"
internal const val OTHER_DEVICE_ID = 7uL

internal fun otherMember(
    role: BridgeMemberRole = BridgeMemberRole.MEMBER,
    access: BridgeMemberAccess = BridgeMemberAccess.S3AccessKey("other-key"),
) = BridgeLibraryMember(
    profile = BridgeProfile(OTHER_MEMBER_ID, OTHER_PERSON, "SP", BridgeHistorySharing.PRIVATE, avatarVersion = null),
    membership =
        otherMembership(
            OTHER_MEMBER_ID,
            role,
            access,
            BridgeActiveDevice(OTHER_DEVICE_ID, "Other phone", isSelf = false, keepsLibrary = false, canRemove = true),
        ),
)
