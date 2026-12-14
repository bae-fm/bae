package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.After
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeMemberRole

/** Each interaction with a second person's page, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class MemberPageInteractionTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private lateinit var device: JoiningDevice

    @Test
    fun aPersonsRowOpensTheirPage() {
        openPeopleWithASecondPerson()

        val counter = compose.counting { compose.clickText(SECOND_PERSON) }

        compose.onNodeWithText("Remove from library").assertIsDisplayed()
        compose.onNodeWithText("Make admin").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_MEMBER_PAGE, counter)
    }

    @Test
    fun makeAdminMakesTheMemberAnAdmin() {
        openTheirPage()

        val counter =
            compose.counting {
                compose.clickText("Make admin")
                compose.waitUntilShows(hasText("Make member"))
                // The change's row ends as done once sync has published it, which the interaction includes.
                compose.waitUntilShows(hasText("Dismiss"))
                compose.awaitSync()
            }

        compose.onNodeWithText("Make member").assertIsDisplayed()
        assertWithinBudget(Interaction.MAKE_ADMIN, counter)
    }

    @Test
    fun makeMemberMakesTheAdminAMember() {
        openTheirPage(BridgeMemberRole.ADMIN)

        val counter =
            compose.counting {
                compose.clickText("Make member")
                compose.waitUntilShows(hasText("Make admin"))
                compose.waitUntilShows(hasText("Dismiss"))
                compose.awaitSync()
            }

        compose.onNodeWithText("Make admin").assertIsDisplayed()
        assertWithinBudget(Interaction.MAKE_MEMBER, counter)
    }

    @Test
    fun removeFromLibraryAsksFirst() {
        openTheirPage()

        val counter = compose.counting { compose.clickText("Remove from library") }

        compose.onNodeWithText("Remove $SECOND_PERSON?").assertIsDisplayed()
        assertWithinBudget(Interaction.ASK_TO_REMOVE_PERSON, counter)
    }

    @Test
    fun cancelKeepsThePerson() {
        openTheirPage()
        compose.clickText("Remove from library")

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Remove $SECOND_PERSON?").assertDoesNotExist()
        compose.onNodeWithText("Remove from library").assertIsDisplayed()
        assertWithinBudget(Interaction.CANCEL_PERSON_REMOVAL, counter)
    }

    @Test
    fun removeRemovesThePersonAndReturnsToPeople() {
        openTheirPage()
        compose.clickText("Remove from library")

        val counter =
            compose.counting {
                compose.clickText("Remove")
                compose.waitUntilGone(hasText(SECOND_PERSON))
                compose.waitUntilShows(hasText("Dismiss"))
                compose.awaitSync()
            }

        compose.onNodeWithText("Remove $SECOND_PERSON").assertIsDisplayed()
        compose.onNodeWithText("You").assertIsDisplayed()
        assertWithinBudget(Interaction.CONFIRM_PERSON_REMOVAL, counter)
    }

    private fun openPeopleWithASecondPerson(role: BridgeMemberRole = BridgeMemberRole.MEMBER) {
        compose.startOnTheLibrary()
        device = JoiningDevice((compose.activity.application as BaeTestApp).diagnostics, folder)
        compose.addPerson(device, role)
        compose.openSettings()
        compose.clickText("Library")
        compose.clickText("People and devices")
        compose.waitForText(SECOND_PERSON)
    }

    private fun openTheirPage(role: BridgeMemberRole = BridgeMemberRole.MEMBER) {
        openPeopleWithASecondPerson(role)
        compose.clickText(SECOND_PERSON)
        compose.waitForText("Remove from library")
    }

    @After
    fun closeTheSecondDevice() = device.close()
}
