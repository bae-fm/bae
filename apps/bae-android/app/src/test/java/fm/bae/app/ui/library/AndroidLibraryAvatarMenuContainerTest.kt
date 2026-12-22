package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.foundation.layout.Column
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidLibraryAvatarMenuContainerTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aMemberWhoIsNoAdminCannotInvite() {
        compose.setContent {
            TestTheme {
                Column {
                    PersonMenuItems(
                        isAdmin = false,
                        onAddDevice = {},
                        onInvite = {},
                        onPlaylists = {},
                        onHistory = {},
                        onSettings = {},
                    )
                }
            }
        }

        compose.onNodeWithText("Invite someone").assertDoesNotExist()
        compose.onNodeWithText("Add device").assertExists()
    }
}
