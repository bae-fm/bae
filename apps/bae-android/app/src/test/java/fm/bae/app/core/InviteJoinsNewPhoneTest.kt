package fm.bae.app.core

import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.NewPhoneTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person of a new phone types another device's invite and joins its library: the other device approves the
 * request, and the library opens.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = NewPhoneTestApp::class, qualifiers = "w411dp-h914dp")
class InviteJoinsNewPhoneTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryOpensOnceTheOtherDeviceApproves() {
        val app = compose.activity.application as NewPhoneTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        OtherDevice(app.diagnostics, folder).use { other ->
            val invite = other.inviteCode()
            val library = other.libraryName()
            compose.waitUntilShown("Enter code")
            compose.onNodeWithText("Enter code").performClick()
            compose.onNode(hasSetTextAction()).performTextInput(invite)
            compose.waitForIdle()

            val entered =
                compose.counting {
                    compose.onNodeWithText("Continue").performClick()
                    compose.waitUntilShown("You are invited to $library")
                }
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.ENTER_INVITE, entered))

            compose.onNode(hasSetTextAction()).performTextInput("New Person")
            compose.waitForIdle()
            val joined =
                compose.counting {
                    compose.onNodeWithText("Join").performClick()
                    compose.waitUntilShown("Waiting for Other Person to let you in…")
                }
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.JOIN_WITH_INVITE, joined))

            other.approveJoinRequest()
            compose.waitUntilShown("No albums yet")
            compose.openLibraries()
            compose.requireShown(library)
        }
    }
}
