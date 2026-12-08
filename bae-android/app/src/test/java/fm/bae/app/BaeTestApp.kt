package fm.bae.app

import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/**
 * The app as an interaction test launches it, which the test names in `@Config(application = BaeTestApp::class)`:
 * [BaeApp]'s startup over the bridge built for this machine as the phones' build (bae-bridge/build-android-host.sh),
 * whose keys stay in memory, in Robolectric's folders for the test. The first library it opens holds the run's
 * fixture ([runFixture]). When the test ends, it closes the open library and the host, as the end of the app's process
 * would.
 */
class BaeTestApp : BaeApp() {
    override val uiTestLaunch: UiTestLaunch by lazy {
        val fixture = File(cacheDir, "library.json").apply { writeText(runFixture().toString()) }
        UiTestLaunch(fixture.absolutePath, "UI Test Phone")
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
            host.close()
        }
        diagnostics.close()
        super.onTerminate()
    }
}

/** The title of the run fixture's album of twelve discs. */
const val TWELVE_DISC_ALBUM = "Album 00"

/**
 * The library every interaction test opens: an album of twelve discs, 147 tracks in all, each title 19 characters
 * long.
 */
private fun runFixture(): JSONObject {
    val discs = listOf(16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13)
    val tracks =
        discs.mapIndexed { disc, count ->
            JSONArray((1..count).map { "$TWELVE_DISC_ALBUM Track ${disc + 1}-%02d".format(it) })
        }
    val album =
        JSONObject()
            .put("title", TWELVE_DISC_ALBUM)
            .put("artists", JSONArray(listOf("Artist")))
            .put("discs", JSONArray(tracks))
    return JSONObject().put("albums", JSONArray(listOf(album))).put("playlists", JSONArray())
}

/**
 * The folder for SQLite's temporary tables in this test process. Core names one folder for the whole process, as the
 * app names its cache folder at launch, and refuses another, so every test names this one. Test processes that run at
 * once share it: SQLite gives each temporary file a name of its own.
 */
internal fun processTemporaryTables(): File = File(System.getProperty("java.io.tmpdir"), "bae-temporary-tables").apply { mkdirs() }
