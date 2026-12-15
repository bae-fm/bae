package fm.bae.app.core

import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.activity.SessionPictures
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.library.AndroidLibraryScreenContainer
import fm.bae.app.ui.library.LibraryBrowserState
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The library's screen over a library the real core opens: the bridge built for this machine as the phones' build
 * (bae-bridge/build-android-host.sh), its keys in memory and its folder a temporary one, on a fixture core writes into
 * the library before its services start.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class LibraryScreenOnCoreTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @get:Rule
    val folder = TemporaryFolder()

    private lateinit var library: LibraryOnCore
    private val session get() = library.session

    @Before
    fun openTheLibrary() {
        library = LibraryOnCore(folder, FIXTURE)
    }

    @After
    fun closeTheLibrary() = library.close()

    @Test
    fun theAlbumGridShowsTheLibrarysAlbums() {
        compose.setContent {
            TestTheme {
                SessionPictures(session) {
                    AndroidLibraryScreenContainer(
                        session = session,
                        state = LibraryBrowserState(),
                        launchProblems = emptyList(),
                        onSelectAlbum = {},
                        onSelectComposer = {},
                        onSelectArtist = {},
                        onSelectWork = {},
                        onSettings = {},
                        onLibraries = {},
                        onPlaylists = {},
                        onHistory = {},
                        onAddDevice = {},
                        onInvite = {},
                        onDownloads = {},
                        onSyncStatus = {},
                    )
                }
            }
        }

        // Core delivers the grid's rows on its own threads, so the test waits for the last album added, which the
        // newest-first grid shows first.
        compose.waitUntil(HANG_GUARD_MS) {
            compose.onAllNodesWithText(NEWEST_ALBUM).fetchSemanticsNodes().isNotEmpty()
        }
        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        compose.onNodeWithText(OLDEST_ALBUM).assertIsDisplayed()
        compose.onNodeWithText("Mara Quill").assertIsDisplayed()
        compose.onNodeWithText("The Cold Assassins").assertIsDisplayed()
    }

    private companion object {
        const val OLDEST_ALBUM = "Paper Lanterns"
        const val NEWEST_ALBUM = "Low Tide Hours"

        /** The library's two albums, as bae-app-base's `LibraryFixture` reads them, the newest last. */
        val FIXTURE =
            """
            {
              "albums": [
                {"title": "$OLDEST_ALBUM", "artists": ["The Cold Assassins"], "tracks": ["First Light", "Lantern Song"], "cover": null},
                {"title": "$NEWEST_ALBUM", "artists": ["Mara Quill"], "tracks": ["Harbor Lights", "Second Floor"], "cover": null}
              ],
              "playing": null,
              "playlists": [],
              "works": []
            }
            """.trimIndent()
    }
}
