package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeMemberAccess
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeMemberRoleChange

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class MemberPageInteractionTest : SettingsInteraction() {
    @Test
    fun aPersonsRowOpensTheirPage() {
        settings.giveMember(otherMember())
        compose.openPeople()

        val counter = compose.counting { compose.clickText(OTHER_PERSON) }

        compose.onNodeWithText("Remove from library").assertIsDisplayed()
        compose.onNodeWithText("Make admin").assertIsDisplayed()
        assertEquals(listOf(OTHER_MEMBER_ID), settings.persons.map { it.first })
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.OPEN_MEMBER_PAGE, counter)
    }

    @Test
    fun makeAdminMakesTheMemberAnAdmin() {
        openTheirPage(BridgeMemberRole.MEMBER)

        val counter = compose.counting { compose.clickText("Make admin") }

        compose.onNodeWithText("Make member").assertIsDisplayed()
        compose.onNodeWithText("Dismiss").assertExists()
        assertEquals(listOf(SettingsCall.SetRole(OTHER_MEMBER_ID, BridgeMemberRole.ADMIN)), settings.calls)
        assertWithinBudget(Interaction.MAKE_ADMIN, counter)
    }

    @Test
    fun makeMemberMakesTheAdminAMember() {
        openTheirPage(BridgeMemberRole.ADMIN)

        val counter = compose.counting { compose.clickText("Make member") }

        compose.onNodeWithText("Make admin").assertIsDisplayed()
        compose.onNodeWithText("Dismiss").assertExists()
        assertEquals(listOf(SettingsCall.SetRole(OTHER_MEMBER_ID, BridgeMemberRole.MEMBER)), settings.calls)
        assertWithinBudget(Interaction.MAKE_MEMBER, counter)
    }

    @Test
    fun removeFromLibraryAsksFirst() {
        openTheirPage()

        val counter = compose.counting { compose.clickText("Remove from library") }

        compose.onNodeWithText("Remove $OTHER_PERSON?").assertIsDisplayed()
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.ASK_TO_REMOVE_PERSON, counter)
    }

    @Test
    fun cancelKeepsThePerson() {
        openTheirPage()
        compose.clickText("Remove from library")

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Remove $OTHER_PERSON?").assertDoesNotExist()
        compose.onNodeWithText("Remove from library").assertIsDisplayed()
        assertEquals(emptyList<SettingsCall>(), settings.calls)
        assertWithinBudget(Interaction.CANCEL_PERSON_REMOVAL, counter)
    }

    @Test
    fun removeRemovesThePersonAndReturnsToPeople() {
        openTheirPage()
        compose.clickText("Remove from library")

        val counter = compose.counting { compose.clickText("Remove") }

        compose.onNodeWithText(OTHER_PERSON).assertDoesNotExist()
        compose.onNodeWithText("Remove $OTHER_PERSON").assertIsDisplayed()
        compose.onNodeWithText("You").assertIsDisplayed()
        assertEquals(listOf(SettingsCall.RemoveMember(OTHER_MEMBER_ID)), settings.calls)
        assertWithinBudget(Interaction.CONFIRM_PERSON_REMOVAL, counter)
    }

    private fun openTheirPage(role: BridgeMemberRole = BridgeMemberRole.MEMBER) {
        settings.giveMember(otherMember(role))
        compose.openPeople()
        compose.clickText(OTHER_PERSON)
        compose.onNodeWithText("Remove from library").assertIsDisplayed()
    }
}

internal const val OTHER_PERSON = "Second Person"
private const val OTHER_MEMBER_ID = "other-member"
internal const val OTHER_DEVICE_ID = 7uL

internal fun otherMember(
    role: BridgeMemberRole = BridgeMemberRole.MEMBER,
    access: BridgeMemberAccess = BridgeMemberAccess.S3AccessKey("other-key"),
) = PreviewData
    .person(
        PreviewData.member(id = OTHER_MEMBER_ID, role = role, isSelf = false).copy(
            access = access,
            roleChange =
                BridgeMemberRoleChange(
                    if (role == BridgeMemberRole.MEMBER) BridgeMemberRole.ADMIN else BridgeMemberRole.MEMBER,
                    enabled = true,
                ),
            activeDevices = listOf(BridgeActiveDevice(OTHER_DEVICE_ID, "Other phone", isSelf = false, canRemove = true)),
            activeDeviceCount = 1u,
            formerDevices = emptyList(),
            formerDeviceCount = 0u,
        ),
    ).let { it.copy(profile = checkNotNull(it.profile).copy(name = OTHER_PERSON, initials = "SP")) }
