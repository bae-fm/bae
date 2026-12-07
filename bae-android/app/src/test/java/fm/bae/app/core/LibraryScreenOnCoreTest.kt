package fm.bae.app.core

import android.app.Application
import android.os.Looper
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeLibraryHandle
import fm.bae.app.BugReports
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.NoErrorDisplays
import fm.bae.app.OpenLibrary
import fm.bae.app.OpenLibraryRuntime
import fm.bae.app.SessionStartSubscriptions
import fm.bae.app.data.LibraryOpenProgress
import fm.bae.app.data.SessionMessages
import fm.bae.app.disposeOnMain
import fm.bae.app.plainCreditText
import fm.bae.app.playback.AudioFocus
import fm.bae.app.playback.BaeCorePlayer
import fm.bae.app.playback.PlaybackSystem
import fm.bae.app.ui.SessionPictures
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.library.AndroidLibraryScreenContainer
import fm.bae.app.ui.library.LibraryBrowserState
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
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

    /** The bugs core reported, which a test that passes has none of. */
    private val coreBugs = mutableListOf<String>()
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
        scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        val bugs = BugReports()
        val handle =
            LibraryOpenProgress(host, scope, bugs).use { progress ->
                initAppOnFixture(libraryId, false, fixture.absolutePath, host, progress.opening)
            }
        val started = runBlocking { SessionStartSubscriptions.start(handle) }
        session =
            OpenLibrary(
                libraryId = libraryId,
                appHandle = BridgeLibraryHandle(handle),
                diagnostics = diagnostics,
                stores = started.stores(),
                runtime =
                    OpenLibraryRuntime(
                        playback =
                            BaeCorePlayer(
                                applicationLooper = Looper.getMainLooper(),
                                appHandle = handle,
                                system = PlaybackSystem(context, AudioFocus(context), { false }),
                                creditLineText = ::plainCreditText,
                                scope = scope,
                            ),
                        scope = scope,
                        messages = SessionMessages(scope, NoErrorDisplays),
                        bugs = bugs,
                        errors = NoErrorDisplays,
                    ),
                appContext = context,
            )
    }

    @After
    fun closeTheLibrary() {
        session.disposeOnMain(scope)
        host.close()
        diagnostics.close()
        assertEquals(emptyList<String>(), coreBugs)
    }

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

    private companion object {
        const val OLDEST_ALBUM = "Paper Lanterns"
        const val NEWEST_ALBUM = "Low Tide Hours"

        /** The library's two albums, as bae-library's `LibraryFixture` reads them, the newest last. */
        val FIXTURE =
            """
            {
              "albums": [
                {"title": "$OLDEST_ALBUM", "artists": ["The Cold Assassins"], "tracks": ["First Light", "Lantern Song"], "cover": null},
                {"title": "$NEWEST_ALBUM", "artists": ["Mara Quill"], "tracks": ["Harbor Lights", "Second Floor"], "cover": null}
              ],
              "playing": null,
              "playlists": []
            }
            """.trimIndent()
    }
}
