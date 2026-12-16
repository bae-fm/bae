package fm.bae.app

import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.session.CoreLibraryOpener
import fm.bae.app.uitest.UiTestLaunch
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import org.json.JSONArray
import org.json.JSONObject
import uniffi.bae_bridge.BridgeLibrarySetup
import java.io.File

/**
 * The smoke tests start [BaeApp] over the host build of the bridge. The launch creates a library in Robolectric's
 * test folders and opens it with the fixture. The bridge keeps the keys in memory. The app closes the library and
 * the host at the end of the test.
 */
class BaeTestApp : BaeApp() {
    override val uiTestLaunch: UiTestLaunch by lazy {
        val fixtureFile = File(cacheDir, "library.json").apply { writeText(smokeFixture().toString()) }
        UiTestLaunch(fixtureFile.absolutePath) { host ->
            BridgeLibrarySetup(host).use { setup ->
                host.createLibrary(RUN_LIBRARY, "UI Test", "UI Test Phone", setup).close()
            }
        }
    }

    override val temporaryTables: File get() = processTemporaryTables()

    /** The host build's keys stay in memory and its network code runs on the host, so core needs no JVM. */
    override fun giveCoreTheJvm() = Unit

    override fun onTerminate() {
        if (startupError == null) {
            if (AppSessionHolder.currentSession() != null) {
                val scope = MainScope()
                finishOnMain(scope, "closing the open library") { AppSessionHolder.closeForLibraries(this@BaeTestApp) {} }
                scope.cancel()
            }
            (libraries as CoreLibraryOpener).bridgeHost.close()
        }
        diagnostics.close()
        super.onTerminate()
    }
}

/** The smoke tests use one album with one track. */
private fun smokeFixture(): JSONObject {
    val album =
        JSONObject()
            .put("title", TWELVE_DISC_ALBUM)
            .put("artists", JSONArray(listOf("Artist")))
            .put("discs", JSONArray(listOf(JSONArray(listOf(twelveDiscTrack(1, 1))))))
    return JSONObject()
        .put("albums", JSONArray(listOf(album)))
        .put("playlists", JSONArray())
        .put("works", JSONArray())
}

/**
 * The folder for SQLite's temporary tables in this test process. Core names one folder for the whole process, as the
 * app names its cache folder at launch, and refuses another, so every test names this one. Test processes that run at
 * once share it: SQLite gives each temporary file a name of its own.
 */
private fun processTemporaryTables(): File = File(System.getProperty("java.io.tmpdir"), "bae-temporary-tables").apply { mkdirs() }
