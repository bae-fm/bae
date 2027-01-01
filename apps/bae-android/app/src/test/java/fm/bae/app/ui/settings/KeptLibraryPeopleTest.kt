package fm.bae.app.ui.settings

import android.app.Application
import android.content.Context
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.test.core.app.ApplicationProvider
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.LocalErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.R
import fm.bae.app.shots.anaWhoseMacKeepsTheLibrary
import fm.bae.app.shots.memberCallbacks
import fm.bae.app.shots.openInvite
import fm.bae.app.ui.TestTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_settings.BridgeAdminChanges
import uniffi.bae_bridge_settings.BridgeMemberRole

/** What People and devices says in a library that one of the members' computers keeps. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class KeptLibraryPeopleTest {
    @get:Rule
    val compose = createComposeRule()

    private val context: Context get() = ApplicationProvider.getApplicationContext()

    /** An invite that names nobody is known by its role, when the person made it and when it ends. */
    @Test
    fun anInviteThatNamesNobodySaysItsRoleAndItsDays() {
        val member = openInvite()
        assertEquals("Member invite", member.roleLine(context))
        assertEquals("Made Dec 31, 2:14 PM · Ends Jan 7", member.lifetimeLine(context).replace('\u202f', ' '))
        assertEquals("The member invite that ends Jan 7 will stop working.", member.cancelLine(context))

        val admin = member.copy(role = BridgeMemberRole.ADMIN)
        assertEquals("Admin invite", admin.roleLine(context))
        assertEquals("The admin invite that ends Jan 7 will stop working.", admin.cancelLine(context))
    }

    /** An admin learns why there is no Remove for the person. A member has no Remove for anybody, and no reason to read. */
    @Test
    fun anAdminLearnsWhyThePersonCannotBeRemoved() {
        val ana = anaWhoseMacKeepsTheLibrary()
        var admin by mutableStateOf(true)
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalErrorDisplays provides NoErrorDisplays) {
                    AndroidSettingsPerson(
                        member = { ana.membership },
                        name = { "Ana" },
                        selfIsAdmin = { admin },
                        adminChanges = { BridgeAdminChanges(emptyList(), any = false) },
                        callbacks = memberCallbacks(),
                        error = { null },
                        onBack = {},
                    )
                }
            }
        }

        val why = context.getString(R.string.person_keeps_library, "Ana’s Mac", "Ana")
        compose.onNodeWithText(why).assertIsDisplayed()
        compose.onNodeWithText("Keeps this library").assertIsDisplayed()
        compose.onNodeWithText("Remove Ana").assertDoesNotExist()

        admin = false
        compose.waitForIdle()
        compose.onNodeWithText(why).assertDoesNotExist()
    }
}
