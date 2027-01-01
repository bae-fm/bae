package fm.bae.app

import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.session.CoreLibraryOpener
import fm.bae.app.uitest.UiTestLaunch
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withTimeout
import org.json.JSONArray
import org.json.JSONObject
import uniffi.bae_bridge.BridgeAppDir
import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibraryOpening
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeTestState
import uniffi.bae_bridge.initAppOnFixture
import java.io.File
import java.nio.file.Files

/** The grid, rating and playback tests each start with a writable copy of the same local library. */
class BaeTestApp : CoreSmokeTestApp() {
    override fun onCreate() {
        super.onCreate()
        if (startupError == null) {
            val state = fixtureFor(this)
            runBlocking { withTimeout(HANG_GUARD_MS) { bridgeHost.restoreTestState(state) } }
        }
    }

    private fun buildFixture(): BridgeTestState =
        runBlocking(Dispatchers.IO) {
            withTimeout(HANG_GUARD_MS) {
                val home = Files.createTempDirectory(cacheDir.toPath(), "smoke-library").toFile()
                val fixture = writeSmokeFixture(home)
                BridgeAppDir(home.absolutePath).use { appDir ->
                    BridgeHost(diagnostics, appDir, audioFocus, multicast = null).use { host ->
                        val libraryId = createSmokeLibrary(host)
                        BridgeLibraryOpening(host).use { opening ->
                            initAppOnFixture(libraryId, false, fixture, host, opening).use { library ->
                                library.closeLibrary(null)
                            }
                        }
                        host.copyTestState()
                    }
                }
            }
        }

    private companion object {
        private var fixture: BridgeTestState? = null

        // Robolectric creates an application for each test. Its smoke tests share this closed snapshot.
        @Synchronized
        fun fixtureFor(app: BaeTestApp): BridgeTestState = fixture ?: app.buildFixture().also { fixture = it }
    }
}

/** The creation test starts with no library and asks the launch to create and open one. */
class CreatedAtLaunchTestApp : CoreSmokeTestApp() {
    override val uiTestLaunch: UiTestLaunch by lazy {
        UiTestLaunch(writeSmokeFixture(cacheDir)) { host -> createSmokeLibrary(host) }
    }
}

/** The host build keeps the keys in memory. Each smoke test closes its library and host at teardown. */
abstract class CoreSmokeTestApp : BaeApp() {
    protected val bridgeHost: BridgeHost get() = (libraries as CoreLibraryOpener).bridgeHost

    override val temporaryTables: File get() = processTemporaryTables()

    /** The host build's keys stay in memory and its network code runs on the host, so core needs no JVM. */
    override fun giveCoreTheJvm() = Unit

    override fun onTerminate() {
        if (startupError == null) {
            if (AppSessionHolder.currentSession() != null) {
                val scope = MainScope()
                finishOnMain(scope, "closing the open library") { AppSessionHolder.closeForLibraries(this@CoreSmokeTestApp) {} }
                scope.cancel()
            }
            bridgeHost.close()
        }
        diagnostics.close()
        super.onTerminate()
    }
}

private suspend fun createSmokeLibrary(host: BridgeHost): String =
    BridgeLibrarySetup(host).use { setup ->
        host.createLibrary(RUN_LIBRARY, "UI Test", "UI Test Phone", setup).use { it.libraryId() }
    }

/** The smoke tests use one album with one track. */
private fun writeSmokeFixture(folder: File): String {
    val album =
        JSONObject()
            .put("title", TWELVE_DISC_ALBUM)
            .put("artists", JSONArray(listOf("Artist")))
            .put("discs", JSONArray(listOf(JSONArray(listOf(twelveDiscTrack(1, 1))))))
    val fixture =
        JSONObject()
            .put("albums", JSONArray(listOf(album)))
            .put("playlists", JSONArray())
            .put("works", JSONArray())
    return File(folder, "library.json").apply { writeText(fixture.toString()) }.absolutePath
}

/**
 * The folder for SQLite's temporary tables in this test process. Core names one folder for the whole process, as the
 * app names its cache folder at launch, and refuses another, so every test names this one. Test processes that run at
 * once share it: SQLite gives each temporary file a name of its own.
 */
private fun processTemporaryTables(): File =
    Files.createDirectories(File(System.getProperty("java.io.tmpdir"), "bae-temporary-tables").toPath()).toFile()
