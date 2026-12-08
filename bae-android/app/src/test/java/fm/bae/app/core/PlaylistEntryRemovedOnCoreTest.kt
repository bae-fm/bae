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
import fm.bae.app.BugReports
import fm.bae.app.CoreAnswered
import fm.bae.app.CoreWaits
import fm.bae.app.LibraryListing
import fm.bae.app.LocalBugReports
import fm.bae.app.LocalCoreWaits
import fm.bae.app.OpenLibrary
import fm.bae.app.SessionStartSubscriptions
import fm.bae.app.counting
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.LocalImageStore
import fm.bae.app.disposeOnMain
import fm.bae.app.playback.AudioFocus
import fm.bae.app.readsContext
import fm.bae.app.testSession
import fm.bae.app.ui.SessionActions
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.library.LibraryDestination
import fm.bae.app.ui.library.LibraryDestinationScreen
import fm.bae.app.ui.library.LibraryNavigator
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeBugReporter
import uniffi.bae_bridge.BridgeDiagnostics
import uniffi.bae_bridge.BridgeDiagnosticsConfig
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.configureDiagnostics
import uniffi.bae_bridge.initAppOnFixture
import uniffi.bae_bridge.setTemporaryDirectory
import java.io.File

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

    /** The bugs core reported, which a test that passes has none of. */
    private val coreBugs = mutableListOf<String>()
    private val waits = CoreWaits()
    private lateinit var diagnostics: BridgeDiagnostics
    private lateinit var host: BridgeHost
    private lateinit var scope: CoroutineScope
    private lateinit var session: OpenLibrary

    @Before
    fun openTheLibrary() {
        val context = RuntimeEnvironment.getApplication()
        diagnostics = configureDiagnostics(BridgeDiagnosticsConfig.Disabled, RecordingBugReporter(coreBugs))
        setTemporaryDirectory(folder.newFolder("cache").absolutePath)
        host = BridgeHost(diagnostics, BridgeAppDir(folder.newFolder("home").absolutePath), AudioFocus(context))
        val libraryId =
            runBlocking {
                host.createLibrary(null, "Test Person", "Test Phone", BridgeLibrarySetup(host)).use { it.libraryId() }
            }
        val fixture = File(folder.root, "library.json").apply { writeText(FIXTURE) }
        scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate + waits.readsContext)
        val bugs = BugReports()
        val handle =
            LibraryOpenProgress(host, scope, bugs).use { progress ->
                initAppOnFixture(libraryId, false, fixture.absolutePath, host, progress.opening)
            }
        val counted = waits.counting(handle)
        val started = runBlocking { SessionStartSubscriptions.start(counted) }
        session =
            testSession(
                libraryId = libraryId,
                appHandle = counted,
                diagnostics = diagnostics,
                stores = started.stores(),
                scope = scope,
                bugs = bugs,
            )
        session.wireUp(scope, started)
        compose.registerIdlingResource(CoreAnswered(waits))
    }

    @After
    fun closeTheLibrary() {
        session.disposeOnMain(scope)
        scope.cancel()
        host.close()
        diagnostics.close()
        assertEquals(emptyList<String>(), coreBugs)
    }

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

    /** Keeps each bug core reports in [bugs]. */
    private class RecordingBugReporter(
        private val bugs: MutableList<String>,
    ) : BridgeBugReporter {
        override fun report(
            operation: String,
            detail: String,
        ) {
            synchronized(bugs) { bugs += "$operation: $detail" }
        }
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

        /** One album, and the playlist [PLAYLIST] of its two tracks, as bae-library's `LibraryFixture` reads them. */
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
              ]
            }
            """.trimIndent()
    }
}
