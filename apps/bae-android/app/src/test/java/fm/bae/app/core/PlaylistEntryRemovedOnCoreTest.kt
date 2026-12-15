package fm.bae.app.core

import android.app.Application
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.CoreWaits
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalCoreWaits
import fm.bae.app.activity.LibraryDestinationScreen
import fm.bae.app.activity.LibraryNavigator
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.session.LibraryListing
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.navigation.LibraryDestination
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * A playlist entry the person removes through its menu is gone from the playlist once the app settles, over a library
 * the real core opens (bae-bridge/build-android-host.sh). The removal's call returns before core runs the playlist's
 * read again, so the compose rule's idle wait finds the change only through core's count of undelivered changes.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class, qualifiers = "w411dp-h914dp")
class PlaylistEntryRemovedOnCoreTest {
    @get:Rule
    val compose = createComposeRule()

    @get:Rule
    val folder = TemporaryFolder()

    private val waits = CoreWaits()
    private lateinit var library: LibraryOnCore
    private val session get() = library.session

    @Before
    fun openTheLibrary() {
        library = LibraryOnCore(folder, FIXTURE, waits)
        compose.registerIdlingResource(CoreAnswered(waits))
    }

    @After
    fun closeTheLibrary() = library.close()

    @Test
    fun aRemovedEntryIsGoneOnceTheAppSettles() {
        showPlaylists()
        compose.onNodeWithText(PLAYLIST).performClick()
        compose.waitForIdle()
        compose.onNodeWithText(KEPT).assertIsDisplayed()

        compose.onNodeWithText(REMOVED).performTouchInput { longClick() }
        compose.onNodeWithText("Remove from playlist").performClick()
        compose.waitForIdle()

        compose.onNodeWithText(REMOVED).assertDoesNotExist()
        compose.onNodeWithText(KEPT).assertIsDisplayed()
    }

    /** The library's Playlists page, as the person reaches it, with the app's navigation over it. */
    private fun showPlaylists() {
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalImageStore provides ImageStore.unresolved(),
                    LocalBugReports provides session.bugs,
                    LocalCoreWaits provides waits,
                ) {
                    val navigator = remember { LibraryNavigator().apply { push(LibraryDestination.Playlists) } }
                    val top = checkNotNull(navigator.top)
                    LibraryDestinationScreen(
                        session = session,
                        destination = top.destination,
                        libraries = MutableStateFlow(LibraryListing.Unlisted),
                        onBack = { navigator.pop() },
                        backLabel = "Back to library",
                        onPush = navigator::push,
                        actions = noActions,
                    )
                }
            }
        }
        compose.waitForIdle()
    }

    private val noActions =
        SessionActions(
            oauthProviders = null,
            switchLibrary = {},
            resetDevice = {},
            restoreFromCode = {},
            leaveLibrary = {},
            reloadLibraries = {},
        )

    private companion object {
        const val PLAYLIST = "Late night"
        const val KEPT = "Two Lamps above Brindle Cut"
        const val REMOVED = "Footpath past the Tile Kiln"

        /** One album, and the playlist [PLAYLIST] of its two tracks, as bae-app-base's `LibraryFixture` reads them. */
        val FIXTURE =
            """
            {
              "albums": [
                {"title": "Paper Lanterns", "artists": ["The Cold Assassins"], "tracks": ["$KEPT", "$REMOVED"], "cover": null}
              ],
              "playing": null,
              "playlists": [
                {"name": "$PLAYLIST", "tracks": [
                  {"album": "Paper Lanterns", "track": "$KEPT"},
                  {"album": "Paper Lanterns", "track": "$REMOVED"}
                ]}
              ],
              "works": []
            }
            """.trimIndent()
    }
}
